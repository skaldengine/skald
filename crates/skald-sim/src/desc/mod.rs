//! Eine Simulation als Text: `sims/<name>.toml` und alles in `sims/<name>/`. Jede Datei darf jede Tabelle enthalten.
mod factory;
mod house;
mod kind;
mod people;
mod share;
mod start;
mod street;
mod trade;

pub use factory::{FactoryDesc, PartDesc, PartIs};
pub use house::{BuildingDesc, Cost, Emit, Solid};
pub use kind::{FieldDesc, KindDesc, LookDesc};
pub use people::{NeedDesc, PeopleDesc, PlanDesc, SicknessDesc};
pub use share::{ShareDesc, ShareWay};
pub use start::{StartBuilding, StartDesc, StartPart, StartRoad, StartTown, StartZone};
pub use street::{RoadDesc, SupplyDesc, ZoneDesc};
pub use trade::{CartDesc, FireDesc, GoodsDesc, RecipeDesc, TradeDesc};

use crate::{
    flow::GoalDesc,
    layer::LayerDesc,
    rule::{Formula, RuleDesc},
};
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TimeDesc {
    /// Sekunden je Schritt
    pub tick: f32,
    /// Sekunden je Tag
    pub day: f32,
    /// Tage je Jahr
    pub year: f32,
    /// Stunde, zu der es losgeht
    pub hour: f32,
    pub speeds: Vec<f32>,
    /// Höchstens so viele Schritte je Bild
    pub most: u32,
}
impl Default for TimeDesc {
    fn default() -> Self {
        Self { tick: 0.25, day: 1200.0, year: 12.0, hour: 6.0, speeds: vec![1.0, 3.0, 10.0, 30.0, 100.0], most: 64 }
    }
}
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GroundDesc {
    pub area: [f32; 4],
    pub cell: f32,
    pub slope: f32,
    pub steep: f32,
    pub shore: f32,
}
impl Default for GroundDesc {
    fn default() -> Self {
        Self { area: [-128.0, -128.0, 128.0, 128.0], cell: 4.0, slope: 20.0, steep: 40.0, shore: 0.1 }
    }
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SimDesc {
    pub time: Option<TimeDesc>,
    pub ground: Option<GroundDesc>,
    pub param: BTreeMap<String, f32>,
    pub layer: BTreeMap<String, LayerDesc>,
    pub kind: BTreeMap<String, KindDesc>,
    pub goal: BTreeMap<String, GoalDesc>,
    pub rule: Vec<RuleDesc>,
    pub series: BTreeMap<String, Formula>,
    pub look: BTreeMap<String, LookDesc>,
    pub goods: BTreeMap<String, GoodsDesc>,
    pub recipe: BTreeMap<String, RecipeDesc>,
    pub building: BTreeMap<String, BuildingDesc>,
    pub people: Option<PeopleDesc>,
    pub need: BTreeMap<String, NeedDesc>,
    pub plan: BTreeMap<String, PlanDesc>,
    pub sickness: BTreeMap<String, SicknessDesc>,
    pub carts: Option<CartDesc>,
    pub trade: Option<TradeDesc>,
    pub road: BTreeMap<String, RoadDesc>,
    pub supply: BTreeMap<String, SupplyDesc>,
    pub zone: BTreeMap<String, ZoneDesc>,
    pub fire: Option<FireDesc>,
    pub share: Option<ShareDesc>,
    pub factory: Option<FactoryDesc>,
    pub part: BTreeMap<String, PartDesc>,
    pub start: StartDesc,
}
impl SimDesc {
    /// Aus mehreren Dateien: Name und Inhalt. `changes`: Pfade wie `param.rain` mit neuen Werten, für Versuche
    pub fn read(files: &[(String, String)], changes: &[(String, String)]) -> Result<Self> {
        let mut all = Self::default();
        let mut open: Vec<bool> = vec![false; changes.len()];
        for (name, text) in files {
            let mut text = text.clone();
            if !changes.is_empty() {
                let mut t: toml::Table = toml::from_str(&text).with_context(|| name.clone())?;
                for ((key, v), done) in changes.iter().zip(&mut open).filter(|c| !*c.1) {
                    *done = replace(&mut t, key, v)?;
                }
                text = toml::to_string(&t)?;
            }
            let one: Self = toml::from_str(&text).with_context(|| name.clone())?;
            all.join(one).with_context(|| name.clone())?;
        }
        if let Some((c, _)) = changes.iter().zip(&open).find(|c| !*c.1) {
            bail!("'{}' does not exist in {}", c.0, files.iter().map(|f| &f.0[..]).collect::<Vec<_>>().join(", "));
        }
        all.check()?;
        Ok(all)
    }
    fn join(&mut self, o: Self) -> Result<()> {
        fn map<T>(a: &mut BTreeMap<String, T>, b: BTreeMap<String, T>, what: &str) -> Result<()> {
            for (k, v) in b {
                ensure!(a.insert(k.clone(), v).is_none(), "[{what}.{k}] exists twice");
            }
            Ok(())
        }
        fn one<T>(a: &mut Option<T>, b: Option<T>, what: &str) -> Result<()> {
            ensure!(a.is_none() || b.is_none(), "[{what}] exists twice");
            *a = a.take().or(b);
            Ok(())
        }
        one(&mut self.time, o.time, "time")?;
        one(&mut self.ground, o.ground, "ground")?;
        one(&mut self.people, o.people, "people")?;
        one(&mut self.carts, o.carts, "carts")?;
        one(&mut self.trade, o.trade, "trade")?;
        one(&mut self.fire, o.fire, "fire")?;
        one(&mut self.share, o.share, "share")?;
        one(&mut self.factory, o.factory, "factory")?;
        map(&mut self.part, o.part, "part")?;
        map(&mut self.param, o.param, "param")?;
        map(&mut self.layer, o.layer, "layer")?;
        map(&mut self.kind, o.kind, "kind")?;
        map(&mut self.goal, o.goal, "goal")?;
        map(&mut self.series, o.series, "series")?;
        map(&mut self.look, o.look, "look")?;
        map(&mut self.goods, o.goods, "goods")?;
        map(&mut self.recipe, o.recipe, "recipe")?;
        map(&mut self.building, o.building, "building")?;
        map(&mut self.need, o.need, "need")?;
        map(&mut self.plan, o.plan, "plan")?;
        map(&mut self.sickness, o.sickness, "sickness")?;
        map(&mut self.road, o.road, "road")?;
        map(&mut self.supply, o.supply, "supply")?;
        map(&mut self.zone, o.zone, "zone")?;
        self.rule.extend(o.rule);
        self.start.join(o.start)
    }
    /// Passen die Namen zusammen?
    fn check(&self) -> Result<()> {
        let t = self.time();
        ensure!(t.tick > 0.0 && t.day > t.tick * 24.0, "[time]: a day has to be longer than 24 ticks");
        ensure!((t.day / t.tick).fract().abs() < 1e-3, "[time]: day has to be a multiple of tick");
        let g = self.ground();
        ensure!(g.cell > 0.0, "[ground]: cell has to be larger than 0");
        for n in self.kind.keys() {
            let own = ["cells", "people", "buildings", "carts"].contains(&&n[..]);
            let parts = self.has_factory() && crate::factory::NAMES.contains(&&n[..]);
            ensure!(!own && !parts, "[kind.{n}]: this name belongs to the engine");
        }
        for (n, l) in &self.layer {
            ensure!(l.min <= l.max, "[layer.{n}]: min = {} is larger than max = {}, swap them", l.min, l.max);
            let lies = l.look.is_empty() || self.has_factory();
            ensure!(lies, "[layer.{n}]: only a factory shows the look of a layer on the ground, take it out");
        }
        for (n, r) in &self.recipe {
            self.goods_exist(r.from.keys().chain(r.makes.keys()), &format!("[recipe.{n}]"))?;
            ensure!(r.hours > 0.0, "[recipe.{n}]: hours has to be larger than 0");
            ensure!(r.seconds.is_none_or(|s| s > 0.0), "[recipe.{n}]: seconds has to be larger than 0");
        }
        for (n, b) in &self.building {
            let goods = b.sells.iter().chain(&b.keeps).chain(b.cost.goods()).chain(b.stores.keys());
            self.goods_exist(goods, &format!("[building.{n}]"))?;
            if let Some(r) = b.recipes.iter().find(|r| !self.recipe.contains_key(*r)) {
                bail!("[building.{n}]: there is no [recipe.{r}]");
            }
            let own = |g: &String| self.recipe[g].from.keys().chain(self.recipe[g].makes.keys());
            let used: Vec<&String> = b.recipes.iter().flat_map(own).chain(&b.sells).collect();
            if let Some(g) = b.keeps.iter().find(|g| used.contains(g)) {
                bail!("[building.{n}]: it makes, uses or sells '{g}' and has a store for it, take it out of keeps");
            }
            for s in b.uses.keys().chain(b.gives.keys()) {
                ensure!(self.supply.contains_key(s), "[building.{n}]: there is no [supply.{s}]");
            }
            for l in b.spreads.keys().chain(b.wants.keys()) {
                ensure!(self.layer.contains_key(l), "[building.{n}]: there is no [layer.{l}]");
            }
            ensure!(
                b.chimneys.len() < 2 || b.chimneys.len() == b.looks.len(),
                "[building.{n}]: chimneys needs one place for all looks or one for each, {} looks and {} chimneys",
                b.looks.len(),
                b.chimneys.len()
            );
        }
        for (n, d) in &self.need {
            self.goods_exist(d.goods.iter(), &format!("[need.{n}]"))?;
            ensure!(d.goods.is_empty() != d.at.is_empty(), "[need.{n}] needs either goods or at");
            self.tag_exists(&d.at, &format!("[need.{n}]"))?;
        }
        for (n, p) in &self.plan {
            self.tag_exists(&p.at, &format!("[plan.{n}]"))?;
        }
        if let Some(t) = &self.trade {
            self.goods_exist(t.buys.keys().chain(t.sells.keys()), "[trade]")?;
            self.tag_exists(&t.at, "[trade]")?;
        }
        for (n, z) in &self.zone {
            for b in &z.build {
                ensure!(self.building.contains_key(b), "[zone.{n}]: there is no [building.{b}]");
            }
        }
        self.check_factory()?;
        self.share.iter().try_for_each(ShareDesc::check)?;
        self.start.check(self)
    }
    fn goods_exist<'a>(&self, all: impl Iterator<Item = &'a String>, what: &str) -> Result<()> {
        for g in all {
            let have = || self.goods.keys().cloned().collect::<Vec<_>>().join(", ");
            ensure!(self.goods.contains_key(g), "{what}: there is no [goods.{g}]. Known: {}", have());
        }
        Ok(())
    }
    fn tag_exists(&self, tag: &str, what: &str) -> Result<()> {
        let have = self.building.iter().any(|(n, b)| n == tag || b.tags.iter().any(|t| t == tag));
        ensure!(tag.is_empty() || have, "{what}: no [building] has the tag '{tag}'");
        Ok(())
    }
    pub fn time(&self) -> TimeDesc {
        self.time.clone().unwrap_or_default()
    }
    pub fn ground(&self) -> GroundDesc {
        self.ground.clone().unwrap_or_default()
    }
    pub fn share(&self) -> ShareDesc {
        // Auf Bändern bewegt sich immer alles: Dort ist Mitrechnen viel billiger als Zuhören
        let way = if self.has_factory() { ShareWay::Together } else { ShareWay::Changes };
        self.share.clone().unwrap_or(ShareDesc { way, ..ShareDesc::default() })
    }
    /// Rechnet im Netz nur der Server?
    pub fn is_shared(&self) -> bool {
        self.share.as_ref().is_none_or(|s| s.on)
    }
    /// Gibt es Menschen und Häuser?
    pub fn has_town(&self) -> bool {
        !self.building.is_empty()
    }
    /// Alle Materialien für den Boden, ohne Wiederholungen
    pub fn materials(&self) -> Vec<String> {
        let all = self.road.values().map(|r| &r.look).chain(self.building.values().map(|b| &b.yard));
        let all = all.chain(self.layer.values().map(|l| &l.look));
        let mut v: Vec<String> = all.filter(|m| !m.is_empty()).cloned().collect();
        v.sort();
        v.dedup();
        v
    }
    /// Alle Materialien, die ein Aussehen statt der eigenen tragen kann
    pub fn paints(&self) -> impl Iterator<Item = &String> {
        self.look.values().flat_map(|l| &l.paints).flat_map(|p| p.values())
    }
    /// Alle Modelle, die gebraucht werden. `#` steht für die Nummern gebackener Posen
    pub fn models(&self) -> Vec<String> {
        let looks = self.look.values().flat_map(|l| [&l.model, &l.walk, &l.idle, &l.load]).cloned();
        let decks = self.road.values().flat_map(|r| [r.deck.clone(), r.pier.clone()]);
        let parts = self.part.values().flat_map(|p| p.models()).chain(self.goods.values().map(|g| &g.model)).cloned();
        let all = looks.chain(decks).chain(parts).chain(self.building.values().flat_map(|b| b.looks.iter().cloned()));
        let mut v: Vec<String> = all.filter(|m| !m.is_empty()).collect();
        v.sort();
        v.dedup();
        v
    }
}
/// Einen Wert an einem Pfad ersetzen. `false`: Den Pfad gibt es in dieser Datei nicht
fn replace(t: &mut toml::Table, key: &str, v: &str) -> Result<bool> {
    let mut parts: Vec<&str> = key.split('.').collect();
    let last = parts.pop().context("an empty key")?;
    let mut at = t;
    for p in parts {
        match at.get_mut(p) {
            Some(toml::Value::Table(n)) => at = n,
            _ => return Ok(false),
        }
    }
    let new = toml::from_str::<toml::Table>(&format!("v = {v}"))
        .or_else(|_| toml::from_str(&format!("v = \"{v}\"")))
        .with_context(|| format!("'{v}' is no value for {key}"))?;
    // Neue Schlüssel in vorhandenen Tabellen sind erlaubt: Vorgaben stehen ja nicht in der Datei
    at.insert(last.into(), new["v"].clone());
    Ok(true)
}
