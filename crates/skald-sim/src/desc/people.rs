use super::FieldDesc;
use serde::{Deserialize, Deserializer};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PeopleDesc {
    pub start: u32,
    pub walk: f32,
    pub lives: f32,
    pub births: f32,
    pub arrive: f32,
    pub leave: f32,
    pub wage: f32,
    pub tax: f32,
    pub help: f32,
    pub purse: f32,
    pub fields: BTreeMap<String, FieldDesc>,
    #[serde(deserialize_with = "one_or_more")]
    pub look: Vec<String>,
    #[serde(deserialize_with = "one_or_more")]
    pub child: Vec<String>,
    pub likes: Vec<String>,
}
impl Default for PeopleDesc {
    fn default() -> Self {
        Self {
            start: 0,
            walk: 1.7,
            lives: 70.0,
            births: 0.12,
            arrive: 0.02,
            leave: 0.02,
            wage: 12.0,
            tax: 0.1,
            help: 0.35,
            purse: 60.0,
            fields: BTreeMap::new(),
            look: vec![],
            child: vec![],
            likes: vec![],
        }
    }
}
fn one_or_more<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum How {
        One(String),
        More(Vec<String>),
    }
    Ok(match How::deserialize(d)? {
        How::One(s) => vec![s],
        How::More(v) => v,
    })
}
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct NeedDesc {
    pub lasts: f32,
    pub goods: Vec<String>,
    pub amount: f32,
    pub at: String,
    pub hours: f32,
    pub price: f32,
    pub weight: f32,
    pub deadly: f32,
    pub from: f32,
    pub until: f32,
}
impl Default for NeedDesc {
    fn default() -> Self {
        Self {
            lasts: 1.0,
            goods: vec![],
            amount: 1.0,
            at: String::new(),
            hours: 1.0,
            price: 0.0,
            weight: 1.0,
            deadly: 0.0,
            from: 0.0,
            until: 200.0,
        }
    }
}
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PlanDesc {
    pub age: [f32; 2],
    pub sleep: [f32; 2],
    pub work: Option<[f32; 2]>,
    pub at: String,
    pub share: f32,
}
impl Default for PlanDesc {
    fn default() -> Self {
        Self { age: [0.0, 200.0], sleep: [22.0, 6.0], work: None, at: String::new(), share: 1.0 }
    }
}
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SicknessDesc {
    pub per_year: f32,
    pub catch: f32,
    pub days: f32,
    pub deadly: f32,
    pub immune: f32,
    pub at: String,
}
impl Default for SicknessDesc {
    fn default() -> Self {
        Self { per_year: 1.0, catch: 0.05, days: 5.0, deadly: 0.03, immune: 30.0, at: String::new() }
    }
}
