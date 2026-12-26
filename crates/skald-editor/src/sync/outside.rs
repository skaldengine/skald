use crate::{editor::Editor, toast::Tone};
use skald_edit::{Changes, Foreign, actions::Who};
use std::{
    mem::take,
    time::{Duration, Instant},
};

pub(super) const GLOW: Duration = Duration::from_secs(6);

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
    pub fn disk_changed(&mut self) {
        self.projects.versions.again();
        if self.projects.versions.holds() {
            self.sync.outside = true;
            return;
        }
        self.library.again();
        self.sync.outside = self.docs.p.is_open();
        if self.sync.outside {
            return;
        }
        self.sync.written = true;
        self.docs.know_packages();
        self.docs.touched();
        self.sync.late = take(&mut self.sync.late).then(self.docs.p.take_changes());
        let before = self.docs.p.newest_step();
        let r = match self.docs.p.refresh() {
            Ok(r) => r,
            Err(e) => return log::error!("{e:#}"),
        };
        let mut c = self.docs.p.take_changes();
        if !c.is_empty() {
            self.heed_others(before);
        }
        for (f, e) in &r.errors {
            log::error!("{f}: {e}");
            self.problem = Some(e.clone());
        }
        if !r.files.is_empty() && !c.is_empty() {
            let n = [(c.added.len(), "added"), (c.changed.len(), "changed"), (c.removed.len(), "removed")];
            let parts: Vec<String> = n.iter().filter(|n| n.0 > 0).map(|(n, t)| format!("{n} {t}")).collect();
            let text = format!("{}: {}", r.files.join(", "), parts.join(", "));
            log::info!("Changed from outside: {text}");
            self.toasts.add(Tone::Agent, text);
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
}
