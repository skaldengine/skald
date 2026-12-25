use super::SimDesc;
use anyhow::{Result, ensure};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FactoryDesc {
    pub cell: f32,
    pub refund: f32,
}
impl Default for FactoryDesc {
    fn default() -> Self {
        Self { cell: 1.0, refund: 1.0 }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PartIs {
    Belt,
    Splitter,
    Tunnel,
    Arm,
    #[default]
    Machine,
    Store,
    Load,
    Unload,
    Pole,
    Pipe,
    Rail,
    Switch,
    Wagon,
}
impl PartIs {
    pub fn is_line(self) -> bool {
        matches!(self, Self::Belt | Self::Pipe | Self::Rail | Self::Pole)
    }
    pub fn carries(self) -> bool {
        matches!(self, Self::Belt | Self::Splitter | Self::Tunnel)
    }
    pub fn stocks(self) -> bool {
        matches!(self, Self::Machine | Self::Store | Self::Load | Self::Unload)
    }
}
#[derive(Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PartDesc {
    pub is: PartIs,
    pub size: [u32; 2],
    pub cost: f32,
    pub speed: f32,
    pub seconds: f32,
    pub reach: u32,
    pub around: u32,
    pub power: f32,
    pub gives: f32,
    pub sun: bool,
    pub recipes: Vec<String>,
    pub digs: BTreeMap<String, String>,
    pub wet: bool,
    pub holds: u32,
    pub sells: BTreeMap<String, f32>,
    pub buys: BTreeMap<String, f32>,
    pub open: bool,
    pub model: String,
    pub curve: String,
    pub arm: String,
    pub wire: String,
    pub height: f32,
    pub color: [f32; 3],
}
impl Default for PartDesc {
    fn default() -> Self {
        Self {
            is: PartIs::Machine,
            size: [1, 1],
            cost: 0.0,
            speed: 1.0,
            seconds: 1.0,
            reach: 0,
            around: 3,
            power: 0.0,
            gives: 0.0,
            sun: false,
            recipes: vec![],
            digs: BTreeMap::new(),
            wet: false,
            holds: 100,
            sells: BTreeMap::new(),
            buys: BTreeMap::new(),
            open: false,
            model: String::new(),
            curve: String::new(),
            arm: String::new(),
            wire: String::new(),
            height: 0.4,
            color: [0.55, 0.6, 0.65],
        }
    }
}
impl PartDesc {
    pub fn far(&self) -> u32 {
        match (self.reach, self.is) {
            (0, PartIs::Arm) => 1,
            (0, PartIs::Tunnel) => 5,
            (0, PartIs::Pole) => 7,
            (n, _) => n,
        }
    }
    pub fn models(&self) -> [&String; 4] {
        [&self.model, &self.curve, &self.arm, &self.wire]
    }
}
const LARGE: u32 = 16;
const GOODS: usize = 250;

fn whole(v: f32) -> bool {
    v > 0.0 && v.fract() == 0.0 && v <= 10_000.0
}
impl SimDesc {
    pub fn factory(&self) -> FactoryDesc {
        self.factory.clone().unwrap_or_default()
    }
    pub fn has_factory(&self) -> bool {
        !self.part.is_empty()
    }
    pub(super) fn check_factory(&self) -> Result<()> {
        if !self.has_factory() {
            let none = self.start.part.is_empty() && self.start.run.is_empty();
            ensure!(none && self.factory.is_none(), "a factory needs parts: write a [part.<name>]");
            return Ok(());
        }
        ensure!(!self.has_town(), "one simulation cannot have both [building] and [part]: write two files");
        let f = self.factory();
        ensure!((0.1..=16.0).contains(&f.cell), "[factory]: cell is in metres, from 0.1 to 16");
        ensure!((0.0..=1.0).contains(&f.refund), "[factory]: refund is a share from 0 to 1");
        ensure!(self.goods.len() <= GOODS, "a factory has at most {GOODS} goods");
        for (n, r) in &self.recipe {
            let all = r.from.values().chain(r.makes.values());
            for v in all {
                ensure!(whole(*v), "[recipe.{n}]: in a factory every amount is a whole number, not {v}");
            }
        }
        self.part.iter().try_for_each(|(n, p)| self.check_part(n, p))
    }
    fn check_part(&self, n: &str, p: &PartDesc) -> Result<()> {
        use PartIs::*;
        let what = format!("[part.{n}]");
        self.goods_exist(p.digs.keys().chain(p.sells.keys()).chain(p.buys.keys()), &what)?;
        for r in &p.recipes {
            ensure!(self.recipe.contains_key(r), "{what}: there is no [recipe.{r}]");
        }
        for (g, l) in &p.digs {
            ensure!(self.layer.contains_key(l), "{what}: there is no [layer.{l}] to dig {g} from");
        }
        let large = p.size.iter().any(|s| *s == 0 || *s > LARGE);
        ensure!(!large, "{what}: size is in cells, from 1 to {LARGE}");
        let one = p.is.stocks() || p.is == Pole || p.is == Pipe || p.size == [1, 1];
        ensure!(one, "{what}: a {:?} covers exactly one cell, take size out", p.is);
        ensure!(p.speed > 0.0 && p.seconds > 0.0, "{what}: speed and seconds have to be larger than 0");
        ensure!(p.power >= 0.0 && p.gives >= 0.0 && p.cost >= 0.0, "{what}: cost, power and gives are never negative");
        ensure!(p.holds > 0 && p.holds <= 1_000_000, "{what}: holds is a number from 1 to 1000000");
        ensure!(
            p.is == Machine || p.recipes.is_empty() && p.gives == 0.0,
            "{what}: only a machine has recipes or gives"
        );
        let (step, name) = match p.is {
            Belt | Splitter | Tunnel => (self.factory().cell / p.speed * 0.25, "speed"),
            Wagon => (self.factory().cell / p.speed, "speed"),
            Arm => (p.seconds * 0.5, "seconds"),
            _ => (f32::MAX, ""),
        };
        let tick = self.time().tick;
        ensure!(step > tick * 0.99, "{what}: too fast, this {name} needs [time] tick = {step} or less, not {tick}");
        let idle = p.recipes.is_empty() && p.gives == 0.0;
        ensure!(p.is != Machine || !idle, "{what}: a machine needs recipes, or gives for power");
        ensure!(p.sells.is_empty() && p.buys.is_empty() || p.is == Store, "{what}: only a store sells and buys");
        ensure!(p.reach <= 64 && p.around <= 64, "{what}: reach and around are in cells, at most 64");
        Ok(())
    }
}
