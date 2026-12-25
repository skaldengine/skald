use crate::{
    input::{Device, button},
    words::{Words, language_name},
};
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pick {
    pub value: String,
    pub label: Words,
    pub missing: Option<String>,
}
impl Pick {
    pub fn new(value: impl Into<String>, label: impl Into<Words>) -> Self {
        Self { value: value.into(), label: label.into(), missing: None }
    }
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
    pub card: String,
    pub lists: BTreeMap<String, Vec<Pick>>,
    pub can: BTreeSet<String>,
    pub keys: HashMap<String, String>,
    pub playstation: bool,
}
impl Machine {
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
