//! Sprache dieser Welt: Texte und Schriften umstellen.
use super::World;
use crate::assets::Speech;
use anyhow::Result;

impl World {
    /// `None`: die Sprache aus dem Spielstand, sonst die des Spiels
    pub fn speak(&mut self, code: Option<&str>) -> Result<()> {
        let saved = self.store.get("_lang").and_then(|l| l.as_str()).map(String::from);
        let known = |l: &String| self.texts.languages.contains(l) || crate::texts::pseudo::is(l);
        let code = match code {
            Some(c) => c.to_string(),
            None => saved.filter(known).unwrap_or_else(|| self.texts.source.clone()),
        };
        if self.texts.language() != code {
            self.select(&code)?;
        }
        if self.ui.kit.language() != code {
            self.ui.kit.set_language(&code);
            self.warm();
        }
        Ok(())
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
