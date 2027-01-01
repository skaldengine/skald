use super::{Event, World};
use crate::{assets::Speech, input::Device, settings::Saved, texts::pseudo};
use anyhow::Result;

#[derive(Clone, Debug, PartialEq)]
pub struct Heard {
    saved: Saved,
    pad: Device,
    keys: usize,
}
impl World {
    fn wanted(&self) -> String {
        let known = |l: &str| self.texts.languages.iter().any(|x| x == l);
        let test = self.store.get("_lang").and_then(|l| l.as_str());
        if let Some(l) = test.filter(|l| pseudo::is(l) || known(l)) {
            return l.into();
        }
        self.desk.language(&self.texts)
    }
    pub fn speak(&mut self, code: Option<&str>) -> Result<()> {
        let code = code.map_or_else(|| self.wanted(), String::from);
        if self.texts.language() != code {
            self.select(&code)?;
        }
        if self.ui.kit.language() != code {
            self.ui.kit.set_language(&code);
            if self.ui.kit.begins(&code) {
                self.warm();
            }
        }
        Ok(())
    }
    pub(crate) fn listen(&mut self) {
        let (d, pad) = (&self.desk, self.hands());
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
    fn hands(&self) -> Device {
        match self.input.pad {
            _ if self.input.steer.is_some() => Device::Wheel,
            true => Device::Pad,
            false => Device::Keys,
        }
    }
    fn name_keys(&self, lang: &str) {
        let (d, s) = (&self.desk, &self.desk.settings);
        let device = self.hands();
        let label = |k: &String| d.machine.key_name(device, k, d.playstation(), lang);
        let all = s.actions.list.iter().filter_map(|a| Some((a.name.clone(), label(s.bound(a, device).first()?))));
        self.ui.kit.name_keys(all.collect());
    }
    fn select(&self, code: &str) -> Result<()> {
        let mut voiced: Vec<_> = self.story.talks.keys().cloned().collect();
        voiced.push("cutscene".into());
        self.texts.select(code, &voiced)
    }
    pub fn revoice(&mut self, speech: Speech) -> Result<()> {
        self.speech = speech;
        self.select(&self.texts.language())
    }
    fn warm(&self) {
        if !self.ui.kit.has_fonts() {
            return;
        }
        let (kit, texts, story) = (self.ui.kit.clone(), self.texts.clone(), self.story.clone());
        let work = move || {
            let mut all = texts.all();
            all.extend(story.texts().into_iter().filter_map(|(k, _, t)| texts.raw(&k, Some(&t))));
            all.push("0123456789 .,:;!?-–—…%+×/()'\"".into());
            kit.warm(&all);
        };
        skald_work::aside("letters", work);
    }
}
