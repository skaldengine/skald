//! Was dieser Rechner zu bieten hat: Bildschirme, Auflösungen, Hochskalierer, Tonausgänge, Mikrofone, Namen der Tasten.
use crate::{
    input::{Device, button},
    words::{Words, language_name},
};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Ein Eintrag einer Liste
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pick {
    pub value: String,
    pub label: Words,
    /// Warum er hier nicht geht
    pub missing: Option<String>,
}
impl Pick {
    pub fn new(value: impl Into<String>, label: impl Into<Words>) -> Self {
        Self { value: value.into(), label: label.into(), missing: None }
    }
    /// Beschriftung auf Englisch und Deutsch
    pub fn both(value: &str, en: &str, de: &str) -> Self {
        let w = [("en", en), ("de", de)].map(|(k, v)| (k.to_string(), v.to_string()));
        Self { value: value.into(), label: Words::Many(w.into()), missing: None }
    }
    pub fn auto() -> Self {
        Self::both("auto", "Automatic", "Automatisch")
    }
    pub fn off() -> Self {
        Self::both("off", "Off", "Aus")
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Machine {
    /// Name der Grafikkarte
    pub card: String,
    /// Listen für `source` in den Optionen
    pub lists: BTreeMap<String, Vec<Pick>>,
    /// Was es kann, z. B. `hdr`
    pub can: BTreeSet<String>,
    /// Beschriftung der Tasten auf der angeschlossenen Tastatur
    pub keys: HashMap<String, String>,
    /// Der Controller hat Knöpfe wie bei PlayStation
    pub playstation: bool,
}
impl Machine {
    /// Auswahl einer Liste. Ohne Fenster gibt es nur, was sich von selbst versteht
    pub fn list(&self, source: &str, languages: &[String]) -> Vec<Pick> {
        if source == "languages" {
            let all = languages.iter().map(|l| Pick::new(&l[..], language_name(l)));
            return std::iter::once(Pick::auto()).chain(all).collect();
        }
        self.lists.get(source).cloned().unwrap_or_else(|| match source {
            "microphones" => vec![Pick::off(), Pick::auto()],
            _ => vec![Pick::auto()],
        })
    }
    pub fn key_name(&self, d: Device, n: &str, playstation: bool, lang: &str) -> String {
        let own = self.keys.get(n).filter(|_| d == Device::Keys).cloned();
        own.or_else(|| button::label(d, n, playstation, lang)).unwrap_or_else(|| n.into())
    }
}
