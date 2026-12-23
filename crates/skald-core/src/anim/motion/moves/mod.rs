//! `moves/<name>.toml`: wie sich eine Figur mit aufgenommenen Bewegungen fortbewegt. Zustände, jeder mit einer
//! Bewegungssuche, einem Mischraum oder einer einzelnen Aufnahme, und Bedingungen für den Wechsel.
mod blend;
mod machine;
mod single;
mod when;

use super::{
    BoneClip, Mask, PoseSource,
    matching::{Follow, MatchDesc, Table},
};
use crate::{anim::ClipSet, assets::Assets};
use anyhow::{Context, Result, ensure};
use blend::{Blend, BlendDesc, Space};
use machine::Machine;
use serde::Deserialize;
pub use single::Single;
use std::{collections::BTreeMap, sync::Arc};
pub use when::Facts;
use when::When;

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct Desc {
    /// Erster Zustand
    start: String,
    #[serde(default)]
    r#match: BTreeMap<String, MatchDesc>,
    state: BTreeMap<String, StateDesc>,
    /// Eigene Zahlen für Bedingungen und Mischräume, mit Anfangswert
    #[serde(default)]
    param: BTreeMap<String, f32>,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct StateDesc {
    /// Genau eins davon
    r#match: Option<String>,
    blend: Option<BlendDesc>,
    motion: Option<String>,
    /// Animation über dem Oberkörper, während die Beine diesem Zustand folgen
    upper: Option<String>,
    #[serde(default = "full")]
    upper_weight: f32,
    #[serde(default)]
    to: Vec<EdgeDesc>,
}
fn full() -> f32 {
    1.0
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct EdgeDesc {
    state: String,
    when: String,
    #[serde(default = "fade")]
    fade: f32,
}
fn fade() -> f32 {
    0.3
}

enum Body {
    Match(Arc<Table>),
    Blend(Arc<Space>),
    Single(BoneClip),
}
struct State {
    name: String,
    body: Body,
    upper: Option<(BoneClip, f32)>,
    to: Vec<(usize, When, f32)>,
}
impl State {
    fn enter(&self) -> Box<dyn PoseSource> {
        match &self.body {
            Body::Match(t) => Box::new(Follow::new(t.clone())),
            Body::Blend(s) => Box::new(Blend::new(s.clone())),
            Body::Single(c) => Box::new(Single::new(c.clone(), c.take.looped)),
        }
    }
}
/// Fertig geladen, von allen Figuren dieser Art gemeinsam benutzt
pub struct Moves {
    start: usize,
    states: Vec<State>,
    params: BTreeMap<String, f32>,
}

impl Moves {
    pub fn load(a: &Assets, name: &str, clips: &ClipSet) -> Result<Self> {
        let file = format!("moves/{name}.toml");
        let d: Desc = a.toml(&file)?;
        let mut tables = BTreeMap::new();
        for (n, m) in &d.r#match {
            tables.insert(n.clone(), Arc::new(Table::load(&a.libs, name, n, m)?));
        }
        let names: Vec<String> = d.state.keys().cloned().collect();
        let index = |n: &str| {
            names.iter().position(|x| x == n).with_context(|| format!("there is no state '{n}'. Available: {names:?}"))
        };
        let start = index(&d.start).with_context(|| file.clone())?;
        let load = |n: &String, s: StateDesc| -> Result<State> {
            ensure!(
                s.r#match.is_some() as u8 + s.blend.is_some() as u8 + s.motion.is_some() as u8 == 1,
                "needs exactly one of match, blend, motion"
            );
            let body = if let Some(m) = &s.r#match {
                let t = tables.get(m);
                Body::Match(t.with_context(|| format!("there is no [match.{m}] in this file"))?.clone())
            } else if let Some(b) = &s.blend {
                Body::Blend(Arc::new(Space::load(&a.libs, b, &d.param)?))
            } else {
                Body::Single(a.libs.clip(s.motion.as_deref().unwrap_or(""))?)
            };
            let upper = s.upper.as_ref().map(|u| {
                let all = clips.0.keys();
                let c = clips.0.get(u).with_context(|| format!("upper: there is no animation '{u}' in {all:?}"))?;
                let b = c.baked()?;
                let mask = if b.mask.is_full() { Mask::upper() } else { b.mask.clone() };
                Ok::<_, anyhow::Error>((BoneClip { mask, ..b }, s.upper_weight))
            });
            let to = s.to.iter().map(|e| Ok((index(&e.state)?, When::parse(&e.when, &d.param)?, e.fade)));
            Ok(State { name: n.clone(), body, upper: upper.transpose()?, to: to.collect::<Result<_>>()? })
        };
        let states = d.state.into_iter().map(|(n, s)| load(&n, s).with_context(|| format!("{file}, state '{n}'")));
        Ok(Self { start, states: states.collect::<Result<_>>()?, params: d.param })
    }
    /// Neue Figur, die sich so bewegt
    pub fn start(self: &Arc<Self>) -> Box<dyn PoseSource> {
        Box::new(Machine::new(self.clone()))
    }
    pub fn states(&self) -> Vec<&str> {
        self.states.iter().map(|s| s.name.as_str()).collect()
    }
}
