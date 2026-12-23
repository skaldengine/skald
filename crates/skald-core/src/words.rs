//! Text in mehreren Sprachen: `"Schatten"` oder `{ en = "Shadows", de = "Schatten" }`.
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Words {
    One(String),
    Many(BTreeMap<String, String>),
}
impl Default for Words {
    fn default() -> Self {
        Self::One(String::new())
    }
}
impl From<&str> for Words {
    fn from(s: &str) -> Self {
        Self::One(s.into())
    }
}
impl From<String> for Words {
    fn from(s: String) -> Self {
        Self::One(s)
    }
}
impl Words {
    /// In dieser Sprache, sonst auf Englisch, sonst in irgendeiner
    pub fn get(&self, lang: &str) -> &str {
        match self {
            Self::One(s) => s,
            Self::Many(m) => m.get(lang).or_else(|| m.get("en")).or_else(|| m.values().next()).map_or("", |s| s),
        }
    }
    pub fn is_empty(&self) -> bool {
        self.get("en").is_empty()
    }
}
/// Name einer Sprache in dieser Sprache
pub fn language_name(code: &str) -> String {
    let all = [
        ("en", "English"),
        ("de", "Deutsch"),
        ("fr", "Français"),
        ("es", "Español"),
        ("it", "Italiano"),
        ("pt", "Português"),
        ("nl", "Nederlands"),
        ("pl", "Polski"),
        ("sv", "Svenska"),
        ("da", "Dansk"),
        ("nb", "Norsk"),
        ("fi", "Suomi"),
        ("cs", "Čeština"),
        ("tr", "Türkçe"),
        ("hu", "Magyar"),
        ("ro", "Română"),
        ("la", "Latina"),
    ];
    all.iter().find(|l| l.0 == code).map_or_else(|| code.to_uppercase(), |l| l.1.into())
}
