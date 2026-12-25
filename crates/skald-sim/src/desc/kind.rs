use crate::rule::Formula;
use serde::{Deserialize, Deserializer, de::Error};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct KindDesc {
    pub start: u32,
    pub r#where: Option<Formula>,
    pub most: usize,
    pub fields: BTreeMap<String, FieldDesc>,
    pub speed: f32,
    pub turn: f32,
    pub radius: f32,
    pub apart: bool,
    pub ground: bool,
    pub look: String,
}
impl Default for KindDesc {
    fn default() -> Self {
        Self {
            start: 0,
            r#where: None,
            most: 1_000_000,
            fields: BTreeMap::new(),
            speed: 0.0,
            turn: 360.0,
            radius: 0.4,
            apart: true,
            ground: true,
            look: String::new(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum FieldDesc {
    Number(Formula),
    Ref(String),
    Choice(Vec<String>),
}
impl<'de> Deserialize<'de> for FieldDesc {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = toml::Value::deserialize(d)?;
        let Some(t) = v.as_table() else {
            return Formula::deserialize(v).map(Self::Number).map_err(D::Error::custom);
        };
        let words = |v: &toml::Value| v.as_array()?.iter().map(|w| Some(w.as_str()?.to_string())).collect();
        match (t.len(), t.get("to").and_then(|v| v.as_str()), t.get("choice").and_then(words)) {
            (1, Some(k), _) => Ok(Self::Ref(k.into())),
            (1, _, Some(c)) => Ok(Self::Choice(c)),
            _ => Err(D::Error::custom(
                "a field is a number, a formula, { to = \"kind\" } or { choice = [\"a\", \"b\"] }",
            )),
        }
    }
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LookDesc {
    pub model: String,
    pub walk: String,
    pub stride: f32,
    pub idle: String,
    pub idle_time: f32,
    pub load: String,
    pub tints: Vec<[f32; 3]>,
    pub paints: Vec<BTreeMap<String, String>>,
    pub size: Option<[f32; 2]>,
    pub far: f32,
    pub height: f32,
    pub turn: f32,
}
