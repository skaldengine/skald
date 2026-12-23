//! Lippenbewegungen aller Sprachaufnahmen des Spiels, nur Geändertes wird neu gelesen.
use super::{Assets, Take, voice_name};
use crate::{
    scene::CutDesc,
    story::Story,
    texts::{Table, line_key, read_table},
};
use anyhow::Result;
use rayon::prelude::*;
use skald_asset::speech::{Lang, Lips};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

/// Name der Aufnahme → Lippen, siehe [`Take`]
pub type Speech = Arc<HashMap<String, Arc<Lips>>>;
/// Kennung aller Dateien und was daraus wurde
pub(super) type Cache = Arc<Mutex<Option<(Vec<Option<String>>, Speech)>>>;

impl Assets {
    pub fn speech(&self) -> Result<Speech> {
        let all = self.takes()?;
        let keys: Vec<_> = all.iter().flat_map(|t| [Some(t.name.clone()), self.cook.lips_key(t)]).collect();
        if let Some((k, s)) = &*self.speech.lock().unwrap()
            && *k == keys
        {
            return Ok(s.clone());
        }
        // Hier darf kein Schloss offen sein: rayon schiebt beim Warten andere Szenen ein, die dasselbe wollen
        let made: HashMap<_, _> =
            all.par_iter().map(|t| Ok((t.name.clone(), Arc::new(self.cook.lips(t)?)))).collect::<Result<_>>()?;
        let made = Arc::new(made);
        *self.speech.lock().unwrap() = Some((keys, made.clone()));
        Ok(made)
    }
    /// Alle Aufnahmen: aus `speech/`, dann die der Gespräche mit dem Text ihrer Zeile
    pub fn takes(&self) -> Result<Vec<Take>> {
        let own = self.cook.speeches().into_iter().map(|(name, sound)| Take { name, sound, line: None });
        let voices = self.cook.voices();
        let mut out: Vec<Take> = own.collect();
        if voices.is_empty() {
            return Ok(out);
        }
        let lines = self.voiced()?;
        let mut tables: HashMap<String, Table> = HashMap::new();
        for sound in voices {
            let Some(name) = voice_name(&sound) else { continue };
            let Some((code, key)) = name["voice/".len()..].split_once('/') else { continue };
            if !tables.contains_key(code) {
                let f = self.texts.file(code);
                let there = code != self.texts.source && crate::files::exists(&f);
                tables.insert(code.into(), if there { read_table(f)? } else { Table::new() });
            }
            // Ohne Übersetzung sagt die Aufnahme etwas anderes als der Ausgangstext
            let text = lines.get(key).and_then(|(k, own)| match code == self.texts.source {
                true => Some(own),
                false => tables[code].get(k),
            });
            let lang = [("de", Lang::De), ("en", Lang::En)].into_iter().find(|l| l.0 == code).map(|l| l.1);
            // Was in Klammern steht, ändert sich im Spiel. Dann zählt nur der Klang
            let line = text.filter(|t| !t.contains('{')).cloned().zip(lang);
            out.push(Take { name, sound, line: Some(line) });
        }
        Ok(out)
    }
    /// Alle Zeilen, zu denen es Aufnahmen geben kann: `<gespräch>/<schlüssel>` → Schlüssel des Texts und Text
    fn voiced(&self) -> Result<HashMap<String, (String, String)>> {
        let mut out = HashMap::new();
        for t in Story::load(self)?.talks.values() {
            for (key, _, text) in t.texts() {
                out.insert(key["talk.".len()..].replacen('.', "/", 1), (key, text));
            }
        }
        for n in self.list("cutscenes", "toml") {
            // Fehler darin meldet `skald check`
            let Ok(d) = self.toml::<CutDesc>(&format!("cutscenes/{n}.toml")) else { continue };
            for (who, text, id) in d.lines() {
                let key = id.map_or_else(|| line_key(who, text), String::from);
                out.insert(format!("cutscene/{key}"), (format!("cutscene.{n}.{key}"), text.into()));
            }
        }
        Ok(out)
    }
}
