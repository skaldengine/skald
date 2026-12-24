//! Teile, Waren und Rezepte mit Nummern statt Namen, alle Zeiten in Schritten.
use super::col::*;
use crate::{
    desc::{PartDesc, PartIs, SimDesc},
    rule::{CELLS, Stage},
    table::Table,
};
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct Recipe {
    pub name: String,
    pub from: Vec<(usize, u32)>,
    pub makes: Vec<(usize, u32)>,
    pub seconds: f32,
}
#[derive(Clone, Debug)]
pub struct Part {
    pub name: String,
    pub desc: PartDesc,
    pub is: PartIs,
    pub table: usize,
    pub recipes: Vec<usize>,
    /// Preis je Ware, 0 = nicht
    pub sells: Vec<f32>,
    pub buys: Vec<f32>,
    /// Ware und Spalte der Zellen
    pub digs: Vec<(usize, usize)>,
    /// Band: Schritte von Platz zu Platz. Wagen: von Feld zu Feld. Greifer: eine Richtung. Haltestelle: laden
    pub period: u32,
    /// Nächstes Maß für alles, was Ausmaße hat
    pub size: [u32; 2],
}
impl Part {
    pub fn sells_any(&self) -> bool {
        self.sells.iter().any(|p| *p > 0.0)
    }
    pub fn buys_any(&self) -> bool {
        self.buys.iter().any(|p| *p > 0.0)
    }
    /// Eines darf das andere ersetzen: ein schnelles Band ein langsames
    pub fn swaps(&self, o: &Self) -> bool {
        let family = |p: PartIs| match p {
            PartIs::Belt | PartIs::Splitter | PartIs::Tunnel => 1,
            PartIs::Rail | PartIs::Switch => 2,
            p => 10 + p as u32,
        };
        family(self.is) == family(o.is) && self.size == o.size
    }
}
#[derive(Clone, Debug, Default)]
pub struct List {
    pub parts: Vec<Part>,
    pub goods: Vec<String>,
    pub flows: Vec<bool>,
    pub recipes: Vec<Recipe>,
    /// Ohne Masten in der Liste kommt der Strom überall hin
    pub poles: bool,
}
pub fn table_of(is: PartIs) -> usize {
    use PartIs::*;
    match is {
        Belt | Splitter | Tunnel => BELTS,
        Arm => ARMS,
        Machine | Store | Load | Unload => MACHINES,
        Pole | Pipe | Rail | Switch => LINKS,
        Wagon => WAGONS,
    }
}
impl List {
    pub fn new(d: &SimDesc, s: &Stage) -> Self {
        let goods: Vec<String> = d.goods.keys().cloned().collect();
        let find = |g: &String| goods.iter().position(|x| x == g);
        let pairs = |m: &BTreeMap<String, f32>| -> Vec<(usize, u32)> {
            m.iter().filter_map(|(g, v)| Some((find(g)?, *v as u32))).collect()
        };
        let hour = d.time().day / 24.0;
        let recipe = |(n, r): (&String, &crate::desc::RecipeDesc)| Recipe {
            name: n.clone(),
            from: pairs(&r.from),
            makes: pairs(&r.makes),
            seconds: r.seconds.unwrap_or(r.hours * hour),
        };
        let recipes: Vec<Recipe> = d.recipe.iter().map(recipe).collect();
        let cell = d.factory().cell;
        let part = |(n, p): (&String, &PartDesc)| {
            let prices = |m: &BTreeMap<String, f32>| -> Vec<f32> {
                goods.iter().map(|g| m.get(g).copied().unwrap_or(0.0)).collect()
            };
            let seconds = match p.is {
                PartIs::Belt | PartIs::Splitter | PartIs::Tunnel => cell / p.speed * 0.25,
                PartIs::Wagon => cell / p.speed,
                PartIs::Arm => p.seconds * 0.5,
                _ => p.seconds,
            };
            Part {
                name: n.clone(),
                is: p.is,
                table: table_of(p.is),
                recipes: p.recipes.iter().filter_map(|r| recipes.iter().position(|x| x.name == *r)).collect(),
                sells: prices(&p.sells),
                buys: prices(&p.buys),
                digs: p.digs.iter().filter_map(|(g, l)| Some((find(g)?, s.tables[CELLS].col(l)?))).collect(),
                period: ((seconds / s.tick).round() as u32).max(1),
                size: p.size,
                desc: p.clone(),
            }
        };
        Self {
            parts: d.part.iter().map(part).collect(),
            flows: d.goods.values().map(|g| g.flows).collect(),
            poles: d.part.values().any(|p| p.is == PartIs::Pole),
            recipes,
            goods,
        }
    }
    pub fn good(&self, n: &str) -> Option<usize> {
        self.goods.iter().position(|g| g == n)
    }
    /// Stück je Minute auf einem vollen Band dieser Art
    pub fn pace(&self, kind: usize, tick: f32) -> f32 {
        60.0 / (self.parts[kind].period as f32 * tick)
    }
    /// Läufe je Minute in dieser Maschine
    pub fn rate(&self, kind: usize, recipe: usize) -> f32 {
        60.0 * self.parts[kind].desc.speed / self.recipes[recipe].seconds
    }
    /// Liegt in dieser Maschine genug für einen Lauf bereit?
    pub fn fuelled(&self, t: &Table, r: usize) -> bool {
        let c = (t.u(RECIPE)[r] as usize).checked_sub(1).and_then(|c| self.recipes.get(c));
        c.is_some_and(|c| c.from.iter().all(|(g, n)| t.u(STOCK + g)[r] >= *n))
    }
}
