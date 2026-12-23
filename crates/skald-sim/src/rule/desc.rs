//! `[[rule]]`, wie sie in der Datei steht.
use serde::{Deserialize, Deserializer, de::Error};
use std::collections::BTreeMap;

/// Eine Formel. In der Datei darf sie auch einfach eine Zahl sein
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Formula(pub String);
impl<'de> Deserialize<'de> for Formula {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        match toml::Value::deserialize(d)? {
            toml::Value::String(s) => Ok(Self(s)),
            toml::Value::Integer(i) => Ok(Self(i.to_string())),
            toml::Value::Float(f) => Ok(Self(f.to_string())),
            toml::Value::Boolean(b) => Ok(Self((b as u8).to_string())),
            v => Err(D::Error::custom(format!("a number or a formula in quotes belongs here, not {}", v.type_str()))),
        }
    }
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleDesc {
    pub r#for: String,
    #[serde(default)]
    pub name: String,
    /// Sekunden, 0 = in jedem Schritt
    #[serde(default)]
    pub every: f32,
    pub when: Option<Formula>,
    pub claim: Option<Formula>,
    #[serde(default)]
    pub set: BTreeMap<String, Formula>,
    #[serde(default)]
    pub add: BTreeMap<String, Formula>,
    #[serde(default)]
    pub give: BTreeMap<String, Formula>,
    pub to: Option<Formula>,
    pub go: Option<Formula>,
    pub spawn: Option<SpawnDesc>,
    #[serde(default)]
    pub remove: Remove,
    pub event: Option<String>,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpawnDesc {
    pub kind: String,
    #[serde(default = "once")]
    pub count: Formula,
    #[serde(default)]
    pub set: BTreeMap<String, Formula>,
    /// Bis zu so weit daneben
    #[serde(default)]
    pub around: f32,
}
fn once() -> Formula {
    Formula("1".into())
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Remove {
    #[default]
    No,
    Me,
    Claimed,
}
impl<'de> Deserialize<'de> for Remove {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        match toml::Value::deserialize(d)? {
            toml::Value::Boolean(b) => Ok(if b { Self::Me } else { Self::No }),
            toml::Value::String(s) if s == "claimed" => Ok(Self::Claimed),
            v => Err(D::Error::custom(format!("remove is true or \"claimed\", not {v}"))),
        }
    }
}
