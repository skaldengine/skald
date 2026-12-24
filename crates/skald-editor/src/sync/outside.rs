//! Was jemand anders an den Dateien geändert hat, und was für die Shader des Spiels noch zu tun ist.
use crate::{Editor, toast::Tone};
use skald_edit::Changes;
use std::time::Instant;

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
        self.library.again();
        self.sync.outside = self.docs.p.is_open();
        if self.sync.outside {
            return;
        }
        // Was hier noch nicht im Bild ist, bleibt vorgemerkt
        self.sync.late = std::mem::take(&mut self.sync.late).then(self.docs.p.take_changes());
        let r = match self.docs.p.refresh() {
            Ok(r) => r,
            Err(e) => return log::error!("{e:#}"),
        };
        let c = self.docs.p.take_changes();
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
    }
}
