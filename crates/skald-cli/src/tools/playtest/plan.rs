use super::finding::{Finding, Kind};
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use serde::Deserialize;
use skald_core::{assets::Assets, script::Script};
use std::collections::BTreeMap;

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Plan {
    pub hero: Option<String>,
    pub enemies: Vec<String>,
    pub reach: Option<f32>,
    pub aim: Aiming,
    pub probe: Probe,
    pub limits: Limits,
    pub goal: Vec<Goal>,
    pub known: Vec<Known>,
    pub won: Option<String>,
    pub vary: BTreeMap<String, String>,
}
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Aiming {
    #[default]
    Camera,
    Pointer,
}
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Probe {
    pub hp: Option<String>,
    pub max: Option<String>,
    pub foe: Option<String>,
    pub fight: Option<String>,
    pub stamina: Option<String>,
    pub danger: Option<String>,
}
#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct Limits {
    pub fall: f32,
    pub stuck: f32,
    pub numb: f32,
    pub quiet: f32,
    pub camera: f32,
    pub unseen: f32,
    pub deaths: u32,
}
impl Default for Limits {
    fn default() -> Self {
        Self { fall: 6.0, stuck: 5.0, numb: 45.0, quiet: 90.0, camera: 0.6, unseen: 0.7, deaths: 5 }
    }
}
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Known {
    pub kind: Kind,
    pub scene: String,
    pub at: [f32; 3],
    #[serde(default = "around")]
    pub radius: f32,
    pub why: String,
    #[serde(default)]
    pub must: bool,
}
fn around() -> f32 {
    6.0
}
impl Known {
    pub fn is(&self, f: &Finding) -> bool {
        self.kind == f.kind && self.scene == f.scene && f.at.distance(self.at.into()) < self.radius
    }
}
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Goal {
    pub name: String,
    pub scene: Option<String>,
    pub at: Option<[f32; 3]>,
    pub entity: Option<String>,
    pub code: Option<String>,
    pub radius: Option<f32>,
    #[serde(rename = "do")]
    pub act: Option<String>,
    pub done: Option<String>,
    pub within: Option<f32>,
    pub optional: bool,
    pub feet: Option<bool>,
}

impl Plan {
    pub fn load(a: &Assets) -> Result<Self> {
        let p: Self = if a.has("playtest.toml") { a.toml("playtest.toml")? } else { Self::default() };
        for (i, g) in p.goal.iter().enumerate() {
            let ways = [g.at.is_some(), g.entity.is_some(), g.code.is_some()].iter().filter(|x| **x).count();
            ensure!(!g.name.is_empty(), "playtest.toml: [[goal]] number {} has no name", i + 1);
            ensure!(ways == 1, "playtest.toml: goal '{}' needs exactly one of at, entity and code", g.name);
            if let Some(s) = &g.scene {
                ensure!(a.has(&format!("scenes/{s}.toml")), "playtest.toml: goal '{}': no scene '{s}'", g.name);
            }
        }
        Ok(p)
    }
}
impl Goal {
    pub fn place(&self, s: &Script) -> Result<Option<Vec3>> {
        if let Some(p) = self.at {
            return Ok(Some(p.into()));
        }
        let code = match (&self.entity, &self.code) {
            (Some(n), _) => format!("return world:find({n:?})"),
            (_, Some(c)) => c.clone(),
            _ => return Ok(None),
        };
        let v = s.ask(&code).with_context(|| format!("playtest.toml: goal '{}'", self.name))?;
        Ok(serde_json::from_value::<[f32; 3]>(v).ok().map(Vec3::from))
    }
    pub fn radius(&self) -> f32 {
        self.radius.unwrap_or(1.4)
    }
}
