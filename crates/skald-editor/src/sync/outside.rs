//! Eine andere Hand hat Dateien geändert: ein Texteditor, ein Agent, ein zweites Programm.
use crate::{editor::Editor, toast::Tone};
use std::{
    mem::take,
    time::{Duration, Instant},
};

/// So lange bleibt eine fremde Änderung markiert
pub(super) const GLOW: Duration = Duration::from_secs(6);

impl Editor {
    /// Der Dateiwächter hat etwas gemeldet: Fremdes übernehmen, markieren und davon erzählen
    pub fn disk_changed(&mut self) {
        self.library.again();
        self.sync.outside = self.docs.p.is_open();
        if self.sync.outside {
            return;
        }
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
