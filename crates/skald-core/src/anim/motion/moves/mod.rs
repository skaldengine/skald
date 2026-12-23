//! `moves/<name>.toml`: wie sich eine Figur mit aufgenommenen Bewegungen fortbewegt. Zustände, jeder mit einer
//! Bewegungssuche, einem Mischraum oder einer einzelnen Aufnahme, und Bedingungen für den Wechsel.
mod blend;
mod desc;
mod events;
mod explain;
mod hips;
mod layer;
mod machine;
mod round;
mod single;
mod when;

use super::{
    BoneClip, Mask, PoseSource,
    matching::{Follow, Table},
};
use crate::{anim::ClipSet, assets::Assets};
use anyhow::{Context, Result, ensure};
use blend::{Blend, Space};
pub use desc::BodyDesc;
use desc::{Desc, EdgeDesc, StateDesc};
use events::Cue;
use hips::Hips;
use layer::Layer;
use machine::Machine;
pub use round::Round;
use single::Rest;
pub use single::Single;
use std::{collections::BTreeMap, sync::Arc};
pub use when::{Facts, When};

enum Body {
    Match(Arc<Table>),
    Blend(Arc<Space>),
    Single(BoneClip),
    Rest,
}
/// Ausweg in einen anderen Zustand
struct Edge {
    to: usize,
    when: When,
    fade: f32,
}
struct State {
    name: String,
    body: Body,
    /// Name der Suchtabelle
    table: Option<String>,
    upper: Option<(BoneClip, f32)>,
    hips: f32,
    sync: Option<String>,
    to: Vec<Edge>,
}
impl State {
    fn enter(&self) -> Box<dyn PoseSource> {
        let s: Box<dyn PoseSource> = match &self.body {
            Body::Match(t) => Box::new(Follow::new(t.clone())),
            Body::Blend(s) => Box::new(Blend::new(s.clone())),
            Body::Single(c) => Box::new(Single::new(c.clone(), c.take.looped)),
            Body::Rest => Box::new(Rest),
        };
        if self.hips > 0.0 { Box::new(Hips::new(s, self.hips)) } else { s }
    }
}
/// Fertig geladen, von allen Figuren dieser Art gemeinsam benutzt
pub struct Moves {
    start: usize,
    states: Vec<State>,
    /// Auswege aus jedem Zustand
    always: Vec<Edge>,
    layers: Vec<Layer>,
    cues: Vec<Cue>,
    params: BTreeMap<String, f32>,
    pub body: BodyDesc,
}
/// Was beim Laden der Zustände gebraucht wird
struct Load<'a> {
    a: &'a Assets,
    clips: &'a ClipSet,
    tables: BTreeMap<String, Arc<Table>>,
    names: Vec<String>,
    params: &'a BTreeMap<String, f32>,
}
impl Load<'_> {
    fn index(&self, n: &str) -> Result<usize> {
        let i = self.names.iter().position(|x| x == n);
        i.with_context(|| format!("there is no state '{n}'. Available: {:?}", self.names))
    }
    fn edges(&self, all: &[EdgeDesc]) -> Result<Vec<Edge>> {
        let edge = |e: &EdgeDesc| {
            Ok(Edge { to: self.index(&e.state)?, when: When::parse(&e.when, self.params)?, fade: e.fade })
        };
        all.iter().map(edge).collect()
    }
    fn state(&self, n: &str, s: StateDesc) -> Result<State> {
        ensure!(
            s.r#match.is_some() as u8 + s.blend.is_some() as u8 + s.motion.is_some() as u8 + s.rest as u8 == 1,
            "needs exactly one of match, blend, motion, rest"
        );
        ensure!((0.0..=120.0).contains(&s.hips), "hips has to be between 0 and 120");
        let libs = &self.a.libs;
        let body = if let Some(m) = &s.r#match {
            let t = self.tables.get(m);
            Body::Match(t.with_context(|| format!("there is no [match.{m}] in this file"))?.clone())
        } else if let Some(b) = &s.blend {
            Body::Blend(Arc::new(Space::load(libs, b, self.params, false)?))
        } else if s.rest {
            Body::Rest
        } else {
            Body::Single(libs.clip(s.motion.as_deref().unwrap_or(""))?)
        };
        let upper = s.upper.as_ref().map(|u| {
            let all = self.clips.0.keys();
            let c = self.clips.0.get(u).with_context(|| format!("upper: there is no animation '{u}' in {all:?}"))?;
            let b = c.baked()?;
            let mask = if b.mask.is_full() { Mask::upper() } else { b.mask.clone() };
            Ok::<_, anyhow::Error>((BoneClip { mask, ..b }, s.upper_weight))
        });
        let (to, upper) = (self.edges(&s.to)?, upper.transpose()?);
        Ok(State { name: n.into(), body, table: s.r#match, upper, hips: s.hips, sync: s.sync, to })
    }
}

impl Moves {
    pub fn load(a: &Assets, name: &str, clips: &ClipSet) -> Result<Self> {
        let file = format!("moves/{name}.toml");
        let d: Desc = a.toml(&file)?;
        let mut tables = BTreeMap::new();
        for (n, m) in &d.r#match {
            tables.insert(n.clone(), Arc::new(Table::load(&a.libs, name, n, m, &d.param)?));
        }
        let names = d.state.keys().cloned().collect();
        let x = Load { a, clips, tables, names, params: &d.param };
        let start = x.index(&d.start).with_context(|| file.clone())?;
        let always = x.edges(&d.to).with_context(|| format!("{file}, to"))?;
        let states = d.state.into_iter().map(|(n, s)| x.state(&n, s).with_context(|| format!("{file}, state '{n}'")));
        let states = states.collect::<Result<_>>()?;
        let layers = d.layer.into_iter().map(|(n, l)| {
            let l = Layer::load(&n, l, &a.libs, clips, &d.mask, &d.param);
            l.with_context(|| format!("{file}, layer '{n}'"))
        });
        let layers = layers.collect::<Result<_>>()?;
        let cues = d.event.iter().map(Cue::new).collect::<Result<_>>().with_context(|| file.clone())?;
        Ok(Self { start, states, always, layers, cues, body: d.body, params: d.param })
    }
    /// Neue Figur, die sich so bewegt
    pub fn start(self: &Arc<Self>) -> Box<dyn PoseSource> {
        Box::new(Machine::new(self.clone()))
    }
    pub fn states(&self) -> Vec<&str> {
        self.states.iter().map(|s| s.name.as_str()).collect()
    }
}
