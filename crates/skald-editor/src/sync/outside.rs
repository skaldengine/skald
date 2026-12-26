use crate::{editor::Editor, toast::Tone};
use anyhow::Result;
use skald_edit::{
    Before, Changes, Foreign, Refresh,
    actions::{Author, Who},
};
use std::{
    mem::take,
    time::{Duration, Instant},
};

pub(super) const GLOW: Duration = Duration::from_secs(6);
const PATIENCE: Duration = Duration::from_secs(60);

impl Editor {
    pub(super) fn forget_changes(&mut self) {
        let c = self.docs.p.take_changes();
        self.heed_shaders(&c);
    }
    pub(super) fn heed_shaders(&mut self, c: &Changes) {
        if c.files.iter().any(|f| f.starts_with("shaders/")) {
            self.shaders.proof.touch();
        }
    }
    pub fn shaders_renewed(&mut self) {
        self.shaders.proof.turn += 1;
        (self.sync.seen, self.sync.last) = (u64::MAX, None);
    }
    pub fn show_others(&mut self, since: u64) -> Vec<Foreign> {
        self.show_foreign(|nr| nr > since)
    }
    fn show_foreign(&mut self, fits: impl Fn(u64) -> bool) -> Vec<Foreign> {
        let new = self.docs.p.foreign_where(|nr, by| fits(nr) && by.kind != Who::Human);
        let now = Instant::now();
        self.sync.foreign.extend(new.iter().filter(|f| !f.removed()).map(|f| (f.thing, now)));
        new
    }
    pub fn heed_others(&mut self, since: u64) {
        let new = self.show_others(since);
        self.review.look_again();
        self.review.add(new);
    }
    pub fn heed_again(&mut self, steps: &[u64]) {
        let new = self.show_foreign(|nr| steps.contains(&nr));
        self.review.add(new);
    }
    pub fn hold_disk(&mut self) {
        self.sync.held = Some((Instant::now(), self.docs.p.newest_step()));
    }
    fn holds_disk(&mut self) -> bool {
        self.sync.held = self.sync.held.filter(|h| h.0.elapsed() < PATIENCE);
        self.sync.held.is_some()
    }
    pub fn take_in(&mut self, by: &Author, label: &str, all: &[Before], counts: bool) -> Result<()> {
        let since = self.sync.held.take().map(|h| h.1);
        if self.docs.p.is_open() {
            self.sync.outside = true;
            return Ok(());
        }
        self.docs.know_packages();
        self.docs.touched();
        self.sync.late = take(&mut self.sync.late).then(self.docs.p.take_changes());
        let before = self.docs.p.newest_step();
        let read = self.docs.p.signed(by, |p| p.take_in(label, all))?;
        let changes = self.docs.p.take_changes();
        let mut new = self.show_others(before);
        if counts {
            let is_new = |file: &str| all.iter().any(|(name, was)| was.is_none() && name == file);
            new.retain(|f| !is_new(&f.file));
            self.review.look_again();
            self.review.add(new);
        }
        if let Some(since) = since {
            let missed = |nr: u64, by: &Author| nr > since && nr <= before && by.kind == Who::File;
            let missed = self.docs.p.foreign_where(missed);
            self.review.add(missed);
        }
        self.after_reading(read, changes);
        self.disk_changed();
        Ok(())
    }
    pub fn disk_changed_by_me(&mut self, label: &str) {
        self.sync.own = Some(label.into());
        self.disk_changed();
    }
    pub fn disk_changed(&mut self) {
        self.projects.versions.again();
        if self.projects.versions.holds() || self.holds_disk() {
            self.sync.outside = true;
            return;
        }
        self.library.again();
        self.sync.outside = self.docs.p.is_open();
        if self.sync.outside {
            return;
        }
        self.docs.know_packages();
        self.docs.touched();
        self.sync.late = take(&mut self.sync.late).then(self.docs.p.take_changes());
        let before = self.docs.p.newest_step();
        let own = self.sync.own.take();
        let read = match &own {
            Some(label) => self.docs.p.refresh_own(label),
            None => self.docs.p.refresh(),
        };
        let r = match read {
            Ok(r) => r,
            Err(e) => return log::error!("{e:#}"),
        };
        let c = self.docs.p.take_changes();
        if own.is_none() && !c.is_empty() {
            self.heed_others(before);
        }
        if own.is_none() && !r.files.is_empty() && !c.is_empty() {
            let n = [(c.added.len(), "added"), (c.changed.len(), "changed"), (c.removed.len(), "removed")];
            let parts: Vec<String> = n.iter().filter(|n| n.0 > 0).map(|(n, t)| format!("{n} {t}")).collect();
            let text = format!("{}: {}", r.files.join(", "), parts.join(", "));
            log::info!("Changed from outside: {text}");
            self.toasts.add(Tone::Agent, text);
        }
        self.after_reading(r, c);
    }
    fn after_reading(&mut self, r: Refresh, mut c: Changes) {
        for (f, e) in &r.errors {
            log::error!("{f}: {e}");
            self.problem = Some(e.clone());
        }
        for k in &r.conflicts {
            let what = if k.keys.is_empty() { "something the other deleted".into() } else { k.keys.join(", ") };
            self.toasts.add(Tone::Bad, format!("{}: both sides changed {what}", k.file));
        }
        if self.together.round.is_some() {
            c.files.retain(|f| !f.starts_with("characters/"));
            self.sync.late = take(&mut self.sync.late).then(c);
        } else {
            let drawn = |f: &String| f.starts_with("sprites/") || f.starts_with("tiles/");
            self.sync.late.files.extend(c.files.into_iter().filter(drawn));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_core::files::Workspace;
    use std::path::Path;
    #[test]
    fn a_change_on_the_disk_counts_even_if_the_file_is_not_open() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
        let mut ed = Editor::new(Workspace::shared(&root, &root), "lab");
        ed.docs.apart();
        ed.docs.open("editor").unwrap();
        let (text, stand) = (ed.docs.p.revision(), ed.stand());
        ed.disk_changed();
        assert_eq!(ed.docs.p.revision(), text);
        assert_ne!(ed.stand(), stand);
    }
    #[test]
    fn only_what_somebody_else_wrote_glows() {
        let home = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
        let game = std::env::temp_dir().join(format!("skald_own_{}", std::process::id()));
        std::fs::remove_dir_all(&game).ok();
        std::fs::create_dir_all(game.join("scenes")).unwrap();
        let lamp = |x: u32| format!("[[object]]\nname = \"lamp\"\npos = [{x}, 0, 0]\n");
        let write = |x: u32| std::fs::write(game.join("scenes/start.toml"), lamp(x)).unwrap();
        std::fs::write(game.join("game.toml"), "title = \"own\"\nstart = \"start\"\n").unwrap();
        write(0);
        let (root, name) = Workspace::of(&home, &game);
        let mut ed = Editor::new(root, &name);
        ed.docs.apart();
        ed.docs.open("start").unwrap();
        let thing = ed.docs.p.find("start", "lamp").unwrap();
        for (x, own) in [(1, true), (2, false)] {
            write(x);
            if own {
                ed.disk_changed_by_me("Go back to a version")
            } else {
                ed.disk_changed()
            }
            assert_eq!(ed.docs.p.get(thing, "pos").unwrap()[0], x);
            assert_eq!([ed.sync.foreign.contains_key(&thing), ed.review.has(thing)], [!own; 2], "{x}");
        }
        std::fs::remove_dir_all(game).ok();
    }
}
