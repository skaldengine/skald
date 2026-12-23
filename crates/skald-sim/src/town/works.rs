//! Häuser, Rezepte, Bedürfnisse und Pläne mit Nummern statt Namen.
use super::col::STOCK;
use crate::{
    desc::{BuildingDesc, NeedDesc, PlanDesc, RecipeDesc, SicknessDesc, SimDesc, ZoneDesc},
    rule::{Ask, CELLS, Stage},
};
use anyhow::{Context, Result};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Recipe {
    pub name: String,
    pub from: Vec<(usize, f32)>,
    pub makes: Vec<(usize, f32)>,
    pub hours: f32,
}
#[derive(Clone, Debug)]
pub struct Works {
    pub name: String,
    pub desc: BuildingDesc,
    pub recipes: Vec<usize>,
    pub sells: Vec<usize>,
    /// Zutaten und Waren, die es bestellt
    pub buys: Vec<usize>,
    pub makes: Vec<usize>,
    /// Was es nur für andere bereithält
    pub keeps: Vec<usize>,
    pub cost: Vec<(usize, f32)>,
    pub uses: Vec<(usize, f32)>,
    pub gives: Vec<(usize, f32)>,
    /// Spalte der Zellen, Menge je Sekunde, Umkreis
    pub spreads: Vec<(usize, f32, f32)>,
    pub likes: Vec<(usize, f32)>,
    /// Zellen, auf denen es stehen darf
    pub on: Option<Ask>,
    pub carts: u32,
    /// Platz je Ware
    pub store: Vec<f32>,
    /// Hier geht es nach draußen
    pub gate: bool,
}
impl Works {
    pub fn is_a(&self, tag: &str) -> bool {
        !tag.is_empty() && (self.name == tag || self.desc.tags.iter().any(|t| t == tag))
    }
    /// Ein Betrieb, Laden oder Speicher, kein reines Wohnhaus
    pub fn trades(&self) -> bool {
        self.desc.workers > 0 || !self.sells.is_empty() || !self.keeps.is_empty()
    }
    pub fn size(&self) -> glam::Vec2 {
        self.desc.size.into()
    }
}
#[derive(Clone, Debug)]
pub struct Need {
    pub name: String,
    pub desc: NeedDesc,
    pub goods: Vec<usize>,
    /// Nummer in [`Lists::tags`]
    pub at: Option<usize>,
}
/// Alles Übersetzte
#[derive(Clone, Debug, Default)]
pub struct Lists {
    pub goods: Vec<String>,
    pub base: Vec<f32>,
    pub spoils: Vec<f32>,
    /// Geteilt, denn jedes Haus nimmt sie jede Stunde in die Hand
    pub recipes: Vec<Arc<Recipe>>,
    pub works: Vec<Arc<Works>>,
    pub needs: Vec<Need>,
    pub plans: Vec<(PlanDesc, Option<usize>)>,
    pub sick: Vec<(String, SicknessDesc, Option<usize>)>,
    pub zones: Vec<(String, ZoneDesc, Vec<usize>)>,
    pub supplies: Vec<String>,
    /// Kennwörter, nach denen jemand sucht
    pub tags: Vec<String>,
    pub likes: Vec<usize>,
    pub fire: Option<usize>,
    /// Preise draußen, 0 = wird nicht gehandelt
    pub buys_out: Vec<f32>,
    pub sells_out: Vec<f32>,
}
impl Lists {
    pub fn new(d: &SimDesc) -> Self {
        let goods: Vec<String> = d.goods.keys().cloned().collect();
        let mut l = Self { goods, supplies: d.supply.keys().cloned().collect(), ..Self::default() };
        (l.base, l.spoils) = d.goods.values().map(|g| (g.price.max(0.01), g.spoils)).unzip();
        let pairs = |l: &Self, m: &std::collections::BTreeMap<String, f32>| -> Vec<(usize, f32)> {
            m.iter().filter_map(|(n, v)| Some((l.good(n)?, *v))).collect()
        };
        l.recipes = d
            .recipe
            .iter()
            .map(|(n, r): (&String, &RecipeDesc)| {
                let (from, makes) = (pairs(&l, &r.from), pairs(&l, &r.makes));
                Arc::new(Recipe { name: n.clone(), from, makes, hours: r.hours })
            })
            .collect();
        for (n, z) in &d.zone {
            let all = z.build.iter().filter_map(|b| d.building.keys().position(|k| k == b)).collect();
            l.zones.push((n.clone(), z.clone(), all));
        }
        l.fire = d.fire.as_ref().and_then(|f| l.tag(&f.at));
        for (n, b) in &d.need {
            let goods = b.goods.iter().filter_map(|g| l.good(g)).collect();
            let at = l.tag(&b.at);
            l.needs.push(Need { name: n.clone(), desc: b.clone(), goods, at });
        }
        for p in d.plan.values() {
            let at = l.tag(&p.at);
            l.plans.push((p.clone(), at));
        }
        // Wer nur für einen Teil gilt, wird zuerst gefragt
        l.plans.sort_by_key(|p| p.0.share >= 1.0);
        for (n, s) in &d.sickness {
            let at = l.tag(&s.at);
            l.sick.push((n.clone(), s.clone(), at));
        }
        l.likes = d.people.iter().flat_map(|p| &p.likes).filter_map(|t| l.tag(t)).collect();
        let (mut out, mut into) = (vec![0.0; l.goods.len()], vec![0.0; l.goods.len()]);
        if let Some(t) = &d.trade {
            pairs(&l, &t.buys).into_iter().for_each(|(g, p)| out[g] = p);
            pairs(&l, &t.sells).into_iter().for_each(|(g, p)| into[g] = p);
        }
        (l.buys_out, l.sells_out) = (out, into);
        l
    }
    fn tag(&mut self, t: &str) -> Option<usize> {
        if t.is_empty() {
            return None;
        }
        Some(self.tags.iter().position(|x| x == t).unwrap_or_else(|| {
            self.tags.push(t.into());
            self.tags.len() - 1
        }))
    }
    pub fn good(&self, n: &str) -> Option<usize> {
        self.goods.iter().position(|g| g == n)
    }
    /// Erst wenn es die Spalten des Bodens gibt
    pub fn houses(&mut self, d: &SimDesc, s: &Stage) -> Result<()> {
        let trade = d.trade.as_ref().map_or("", |t| &t.at[..]);
        for (n, b) in &d.building {
            let recipes: Vec<usize> = b.recipes.iter().filter_map(|r| d.recipe.keys().position(|k| k == r)).collect();
            let sells: Vec<usize> = b.sells.iter().filter_map(|g| self.good(g)).collect();
            let keeps: Vec<usize> = b.keeps.iter().filter_map(|g| self.good(g)).collect();
            let of = |f: fn(&Recipe) -> &Vec<(usize, f32)>| {
                let mut v: Vec<usize> = recipes.iter().flat_map(|r| f(&self.recipes[*r])).map(|g| g.0).collect();
                v.sort();
                v.dedup();
                v
            };
            let (from, makes) = (of(|r| &r.from), of(|r| &r.makes));
            let mut buys: Vec<usize> =
                from.into_iter().chain(sells.iter().copied()).filter(|g| !makes.contains(g)).collect();
            buys.sort();
            buys.dedup();
            let layer = |n: &str| s.tables[CELLS].col(n);
            let supply = |m: &std::collections::BTreeMap<String, f32>| {
                m.iter().filter_map(|(n, v)| Some((self.supplies.iter().position(|s| s == n)?, *v))).collect()
            };
            let on = b.on.as_ref().map(|f| Ask::new(s, "sum", "cells", Some(&f.0), None));
            let works = Works {
                name: n.clone(),
                carts: b.carts.unwrap_or((b.workers > 0 || !sells.is_empty() || !keeps.is_empty()) as u32),
                cost: b.cost.goods().filter_map(|g| Some((self.good(g)?, b.cost.0[g]))).collect(),
                uses: supply(&b.uses),
                gives: supply(&b.gives),
                spreads: b.spreads.iter().filter_map(|(l, e)| Some((layer(l)?, e.0, e.1))).collect(),
                likes: b.wants.iter().filter_map(|(l, w)| Some((layer(l)?, *w))).collect(),
                on: on.transpose().with_context(|| format!("[building.{n}] on"))?,
                store: self.goods.iter().map(|g| b.stores.get(g).copied().unwrap_or(b.store)).collect(),
                gate: false,
                desc: b.clone(),
                recipes,
                sells,
                buys,
                makes,
                keeps,
            };
            let gate = works.is_a(trade);
            self.works.push(Arc::new(Works { gate, ..works }));
        }
        Ok(())
    }
    pub fn stock(&self, g: usize) -> usize {
        STOCK + g
    }
    pub fn coming(&self, g: usize) -> usize {
        STOCK + self.goods.len() + g
    }
    pub fn held(&self, g: usize) -> usize {
        STOCK + self.goods.len() * 2 + g
    }
}
