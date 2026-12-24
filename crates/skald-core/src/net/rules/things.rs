//! `[thing.…]`: welche Dinge geteilt werden und welche Felder jede Sorte auf der Leitung hat.
use super::{
    super::cells::{F, PARTS},
    kind,
};
use crate::world::Entity;
use anyhow::{Result, bail, ensure};
use serde::Deserialize;
use skald_net::share::{Kind, Plan};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ThingDesc {
    #[serde(rename = "match")]
    pub fit: String,
    #[serde(default)]
    fields: BTreeMap<String, String>,
    send: Option<Vec<String>>,
    #[serde(default = "one")]
    priority: f32,
    #[serde(default = "far")]
    range: f32,
    #[serde(default, rename = "for")]
    whom: Whom,
    #[serde(default = "fine")]
    step: f32,
    /// Wer es nicht sehen kann, erfährt nicht, wo es ist
    #[serde(default)]
    pub sight: Sight,
    /// Eigene Felder, die trotzdem jeder erfährt
    #[serde(default)]
    open: Vec<String>,
}
/// `sight`: ja, nein, oder ja und höchstens so weit, Meter
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(untagged)]
pub(super) enum Sight {
    On(bool),
    Metres(f32),
}
impl Default for Sight {
    fn default() -> Self {
        Self::On(false)
    }
}
impl Sight {
    pub fn on(self) -> bool {
        !matches!(self, Self::On(false))
    }
}
fn one() -> f32 {
    1.0
}
fn far() -> f32 {
    150.0
}
fn fine() -> f32 {
    0.004
}
/// Wer ein Ding sieht
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Whom {
    #[default]
    All,
    Owner,
    Team,
}
#[derive(Clone, Debug)]
pub(super) enum Fit {
    Tag(String),
    Name(String),
    Model(String),
    Character(String),
}
impl Fit {
    pub fn parse(t: &str) -> Result<Self> {
        let (k, v) = t.split_once(':').unwrap_or(("", t));
        let v = v.trim().to_string();
        Ok(match k {
            "tag" => Self::Tag(v),
            "name" => Self::Name(v),
            "model" => Self::Model(v),
            "character" => Self::Character(v),
            _ => bail!("match = \"{t}\": write \"tag:…\", \"name:…\", \"model:…\" or \"character:…\""),
        })
    }
    fn is(&self, e: &Entity) -> bool {
        match self {
            Self::Tag(t) => e.tags.contains(t),
            Self::Name(n) => e.name == *n,
            Self::Model(m) => e.model == *m,
            Self::Character(c) => e.char.as_ref().is_some_and(|k| k.name == *c),
        }
    }
}
/// Was für ein Ding es ist. Jede Art hat nur die Felder, die sie braucht
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Make {
    Figure,
    Thing,
    /// In 2D
    Picture,
    /// Ein Bild aus Teilen an Knochen
    Puppet,
}
impl Make {
    pub const ALL: [Make; 4] = [Make::Figure, Make::Thing, Make::Picture, Make::Puppet];
    fn of(e: &Entity) -> Self {
        match &e.sprite {
            _ if e.char.is_some() => Self::Figure,
            None => Self::Thing,
            Some(s) if s.rig.is_some() => Self::Puppet,
            Some(_) => Self::Picture,
        }
    }
}
/// Wie eine Sorte Ding auf der Leitung aussieht. Gehört zum Plan mit derselben Nummer
#[derive(Clone, Debug)]
pub struct Sort {
    fit: Fit,
    pub make: Make,
    pub whom: Whom,
    /// Feld jedes Teils der Engine
    pub parts: [Option<usize>; PARTS],
    /// Erstes eigenes Feld
    pub own: usize,
    /// Eigenes Feld `team`
    pub team: Option<usize>,
    /// Weiter ist es nicht zu sehen, Meter. 0 = so weit der Blick reicht
    pub sight: f32,
}
impl Sort {
    pub(super) fn is(&self, e: &Entity) -> bool {
        self.make == Make::of(e) && self.fit.is(e)
    }
}
impl ThingDesc {
    pub fn layout(&self, name: &str, fit: Fit, make: Make) -> Result<(Plan, Sort)> {
        let at = format!("[thing.{name}]");
        ensure!((0.0005..=1.0).contains(&self.step), "{at} step = {}: possible are 0.0005 to 1 m", self.step);
        let mut p = Plan::new(name);
        (p.priority, p.range) = (self.priority.max(0.01), self.range.max(0.0));
        p.add("figure", Kind::Bool);
        if let Some(s) = &self.send {
            for w in s {
                ensure!(F::WORDS.contains(&&w[..]), "{at} send: '{w}' is unknown. Possible: {:?}", F::WORDS);
            }
        }
        let mut parts = [None; PARTS];
        for f in F::ALL.iter().filter(|f| f.suits(make)) {
            if self.send.as_ref().is_none_or(|s| s.iter().any(|w| w == f.word())) {
                parts[*f as usize] = Some(p.add(f.name(), f.kind(self.step, make)));
            }
        }
        p.drift = parts[F::Pos as usize].zip(parts[F::Vel as usize]);
        let (own, mut team) = (p.fields.len(), None);
        for (n, t) in &self.fields {
            ensure!(
                !["owner", "figure", "hidden"].contains(&&n[..]),
                "{at} fields: '{n}' already exists, choose another name"
            );
            let k = p.add(n, kind(t, &format!("{at} fields.{n}"))?);
            team = team.or((n == "team").then_some(k));
        }
        ensure!(
            self.sight.on() || self.open.is_empty(),
            "{at} open needs sight = true: without it everybody knows all fields"
        );
        for n in &self.open {
            ensure!(self.fields.contains_key(n), "{at} open: there is no '{n}' in fields");
        }
        let sight = if let Sight::Metres(m) = self.sight { m } else { 0.0 };
        ensure!(
            !matches!(self.sight, Sight::Metres(m) if !(5.0..=10_000.0).contains(&m)),
            "{at} sight = {sight}: possible are true, false and 5 to 10000 m"
        );
        if self.sight.on() {
            p.hide(|f| ["owner", "figure"].contains(&&f.name[..]) || self.open.contains(&f.name));
        }
        ensure!(p.fields.len() < 200 && p.cells < 1000, "{at}: too many fields");
        ensure!(self.whom != Whom::Team || team.is_some(), "{at} for = \"team\" needs a field called 'team'");
        Ok((p, Sort { fit, make, whom: self.whom, parts, own, team, sight }))
    }
}
