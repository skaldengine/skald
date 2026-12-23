//! Sprache dieser Welt: Texte und Schriften umstellen, Tasten in Texten beschriften.
use super::{Event, World};
use crate::{assets::Speech, input::Device, settings::Saved, texts::pseudo};
use anyhow::Result;

/// Einstellungen, nach denen Texte und Tasten zuletzt gerichtet wurden
#[derive(Clone, Debug, PartialEq)]
pub struct Heard {
    saved: Saved,
    pad: bool,
    /// Tastaturen melden sich erst, wenn das Fenster steht
    keys: usize,
}
impl World {
    /// Was gelten soll: eine Scheinsprache zum Testen, die Wahl des Spielers, die seines Rechners, die des Spiels
    fn wanted(&self) -> String {
        let s = &self.desk.settings;
        let known = |l: &str| self.texts.languages.iter().any(|x| x == l);
        let test = self.store.get("_lang").and_then(|l| l.as_str());
        if let Some(l) = test.filter(|l| pseudo::is(l) || known(l)) {
            return l.into();
        }
        let own = (self.desk.player || s.chosen("game.language")).then(|| s.language()).filter(|l| known(l));
        own.unwrap_or(&self.texts.source).into()
    }
    /// `None`: die Sprache aus den Einstellungen
    pub fn speak(&mut self, code: Option<&str>) -> Result<()> {
        let code = code.map_or_else(|| self.wanted(), String::from);
        if self.texts.language() != code {
            self.select(&code)?;
        }
        if self.ui.kit.language() != code {
            self.ui.kit.set_language(&code);
            self.warm();
        }
        Ok(())
    }
    /// Einmal je Bild: Hat der Spieler Sprache, Tasten oder Gerät gewechselt?
    pub(crate) fn listen(&mut self) {
        let (d, pad) = (&self.desk, self.input.pad);
        let keys = std::sync::Arc::as_ptr(&d.machine) as usize;
        if self.heard.as_ref().is_some_and(|h| (h.pad, h.keys) == (pad, keys) && h.saved == d.settings.saved) {
            return;
        }
        self.heard = Some(Heard { saved: d.settings.saved.clone(), pad, keys });
        let old = self.texts.language();
        if let Err(e) = self.speak(None) {
            log::warn!("{e:#}");
        }
        let now = self.texts.language();
        self.name_keys(&now);
        if now != old {
            self.events.push(Event::Language { now });
        }
    }
    /// Womit man jede Handlung auf dem Gerät auslöst, das der Spieler gerade benutzt
    fn name_keys(&self, lang: &str) {
        let (d, s) = (&self.desk, &self.desk.settings);
        let device = if self.input.pad { Device::Pad } else { Device::Keys };
        let label = |k: &String| d.machine.key_name(device, k, d.playstation(), lang);
        let all = s.actions.list.iter().filter_map(|a| Some((a.name.clone(), label(s.bound(a, device).first()?))));
        self.ui.kit.name_keys(all.collect());
    }
    fn select(&self, code: &str) -> Result<()> {
        let mut voiced: Vec<_> = self.story.talks.keys().cloned().collect();
        voiced.push("cutscene".into());
        self.texts.select(code, &voiced)
    }
    /// Aufnahmen kamen dazu oder klingen jetzt anders
    pub fn revoice(&mut self, speech: Speech) -> Result<()> {
        self.speech = speech;
        self.select(&self.texts.language())
    }
    /// Buchstaben dieser Sprache nebenher zeichnen, damit später keiner beim ersten Auftritt bremst
    fn warm(&self) {
        if !self.ui.kit.has_fonts() {
            return;
        }
        let (kit, texts, story) = (self.ui.kit.clone(), self.texts.clone(), self.story.clone());
        let work = move || {
            let mut all = texts.all();
            all.extend(story.texts().into_iter().filter_map(|(k, _, t)| texts.raw(&k, Some(&t))));
            // Ziffern und Satzzeichen kommen aus Zahlen, die in keinem Text stehen
            all.push("0123456789 .,:;!?-–—…%+×/()'\"".into());
            kit.warm(&all);
        };
        if let Err(e) = std::thread::Builder::new().name("letters".into()).spawn(work) {
            log::warn!("preparing the letters: {e}");
        }
    }
}
