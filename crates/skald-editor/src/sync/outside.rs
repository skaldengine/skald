//! Eine andere Hand hat Dateien geändert: ein Texteditor, ein Agent, ein zweites Programm. Und was für die Shader des
//! Spiels noch zu tun ist.
use crate::{editor::Editor, toast::Tone};
use skald_edit::Changes;
use std::{
    mem::take,
    time::{Duration, Instant},
};

/// So lange bleibt eine fremde Änderung markiert
pub(super) const GLOW: Duration = Duration::from_secs(6);

impl Editor {
    /// Eine Welt aus dem Text von eben zeigt alles davon. Nur Shader müssen noch durch den Übersetzer
    pub(super) fn forget_changes(&mut self) {
        let c = self.docs.p.take_changes();
        self.heed_shaders(&c);
    }
    pub(super) fn heed_shaders(&mut self, c: &Changes) {
        if c.files.iter().any(|f| f.starts_with("shaders/")) {
            self.shaders.proof.touch();
        }
    }
    /// Die Engine benutzt jetzt die neuen Shader. Was an ihnen hing, passt erst jetzt zur Welt
    pub fn shaders_renewed(&mut self) {
        self.shaders.proof.turn += 1;
        (self.sync.seen, self.sync.last) = (u64::MAX, None);
    }
    /// Der Dateiwächter hat etwas gemeldet: Fremdes übernehmen, markieren und davon erzählen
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
        self.docs.touched();
        // Was hier noch nicht im Bild ist, bleibt vorgemerkt
        self.sync.late = take(&mut self.sync.late).then(self.docs.p.take_changes());
        let r = match self.docs.p.refresh() {
            Ok(r) => r,
            Err(e) => return log::error!("{e:#}"),
        };
        let mut c = self.docs.p.take_changes();
        for t in c.added.iter().chain(&c.changed) {
            self.sync.foreign.insert(*t, Instant::now());
        }
        if !c.is_empty() {
            let new = self.docs.p.last_foreign();
            self.review.add(new);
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
            // Eine Runde baut niemand neu, nur weil eine Szene anders ist. Bei Figuren geschieht es ohnehin
            c.files.retain(|f| !f.starts_with("characters/"));
            self.sync.late = take(&mut self.sync.late).then(c);
        } else {
            // Alles andere ist mit dem Text da oder von selbst neu: Bilder und Kacheln, die hier offen sind, nicht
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
    /// Testspieler, `net.toml`, Figuren: Bereiche merken sich, was in Dateien steht, die hier niemand offen hat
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
