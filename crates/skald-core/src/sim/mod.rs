//! Eine Simulation in der Welt: laden, mit der Spielzeit laufen lassen, zeichnen, anklicken. Gerechnet wird in
//! `skald-sim`, das von Bildern und Skripten nichts weiß.
mod bridge;
mod colors;
mod crowd;
mod draw;
mod find;
mod keep;
mod look;
mod paint;
mod report;
mod smoke;
mod solid;

pub use report::person;

use crate::{
    assets::{Assets, Height},
    scene::SceneDesc,
    world::{Event, World},
};
use anyhow::{Context, Result, ensure};
use glam::{Vec2, Vec3};
use look::Looks;
use skald_render::{Colors, FIELD_BLOCK as BLOCK, MaterialDesc, PlanLine, WaterSet};
use skald_sim::{Flat, Id, Land, Sim, SimDesc, town::col::HOUSES};
use std::sync::Arc;

pub struct Living {
    pub name: String,
    pub sim: Sim,
    looks: Looks,
    /// Höhen der Brücken je Stück Straße
    bridges: bridge::Bridges,
    /// Häuser und Brücken, gegen die Figuren laufen
    solid: solid::Solids,
    /// Straßen und Höfe auf dem Boden
    paint: Option<paint::Paint>,
    colors: Option<Colors>,
    /// Wofür die Farbkarte gilt und seit wann
    colored: (String, f32),
    /// Was ein Skript auf den Boden zeichnet
    pub lines: Vec<PlanLine>,
    /// Farbkarte, die gerade über dem Boden liegt
    pub show: Option<String>,
    /// Ausgewählte Dinge: heller gezeichnet
    pub marked: Vec<u64>,
    /// Haus, das man gerade setzen will: Art, Ort, Drehung, passt es?
    pub ghost: Option<Ghost>,
    turn: smoke::Turn,
    /// Wer als Menge gezeichnet wird
    far: crowd::Far,
    /// Zeit, die das letzte Bild brauchte, in Schritten der Simulation
    pub moved: f32,
}
#[derive(Clone, Debug)]
pub struct Ghost {
    pub kind: usize,
    pub at: Vec2,
    pub yaw: f32,
    pub ok: bool,
}
/// Eine Kennung für Skripte: Tabelle und Nummer in einer Zahl
pub fn code(table: usize, id: Id) -> u64 {
    (table as u64) << 32 | id.0 as u64
}
pub fn decode(v: u64) -> (usize, Id) {
    ((v >> 32) as usize, Id(v as u32))
}
/// Was die Welt über den Boden weiß
struct Soil {
    height: Option<Arc<Height>>,
    water: Arc<WaterSet>,
}
impl Land for Soil {
    fn height(&self, x: f32, z: f32) -> f32 {
        self.height.as_ref().map_or(0.0, |h| h.at(x, z))
    }
    fn water(&self, x: f32, z: f32) -> Option<f32> {
        self.water.at(x, z).map(|w| w.y)
    }
}
/// Dateien einer Simulation, wie `skald_sim::SimDesc::read` sie haben will
pub fn files(a: &Assets, name: &str) -> Result<Vec<(String, String)>> {
    let main = format!("sims/{name}.toml");
    ensure!(a.has(&main), "there is no simulation '{name}': {main} does not exist");
    let all = std::iter::once(main).chain(a.below(&format!("sims/{name}"), "toml"));
    all.map(|f| Ok((f.clone(), a.text(&f)?))).collect()
}
/// Materialien, die sie auf den Boden malt
pub(crate) fn sim_materials(d: &SceneDesc, a: &Assets, mats: &[(String, MaterialDesc)]) -> Result<Vec<String>> {
    let Some(n) = &d.sim else { return Ok(vec![]) };
    let all = SimDesc::read(&files(a, n)?, &[])?.materials();
    if let Some(m) = all.iter().find(|m| !mats.iter().any(|x| x.0 == **m)) {
        anyhow::bail!("sims/{n}.toml: there is no material '{m}' for the ground");
    }
    Ok(all)
}
pub(crate) fn sim_models(d: &SceneDesc, a: &Assets) -> Result<Vec<String>> {
    d.sim.as_ref().map_or(Ok(vec![]), |n| models(a, n))
}
/// Boden der ersten Szene, in der diese Simulation läuft, sonst eine trockene Ebene. Für Läufe ohne Welt
pub fn land(a: &Assets, name: &str) -> Result<Box<dyn Land>> {
    for s in a.list("scenes", "toml") {
        if SceneDesc::head(a, &s)?.sim.as_deref() != Some(name) {
            continue;
        }
        let d = SceneDesc::load(a, &s)?;
        let height = match d.height.as_deref() {
            Some("") => None,
            Some(n) => Some(a.height_map(n)?),
            None => a.height.clone(),
        };
        return Ok(Box::new(Soil { height, water: Arc::new(WaterSet::new(&d.water)) }));
    }
    Ok(Box::new(Flat))
}
/// Welche Simulation gemeint ist, wenn keine genannt wird: die der Startszene, sonst die einzige
pub fn usual(a: &Assets) -> Result<String> {
    if let Ok(SceneDesc { sim: Some(n), .. }) = SceneDesc::head(a, &a.info.start) {
        return Ok(n);
    }
    let all = a.list("sims", "toml");
    ensure!(!all.is_empty(), "this game has no simulation: write sims/<name>.toml, see skald docs simulation");
    ensure!(all.len() == 1, "which simulation? {}", all.join(", "));
    Ok(all[0].clone())
}
/// Modelle, die eine Simulation zeichnet
pub fn models(a: &Assets, name: &str) -> Result<Vec<String>> {
    let d = SimDesc::read(&files(a, name)?, &[])?;
    Ok(d.models().iter().flat_map(|m| look::poses(m, &|n| a.cook.has_mesh(n))).collect())
}
impl Living {
    fn new(a: &Assets, w: &World, name: &str) -> Result<Self> {
        let desc = SimDesc::read(&files(a, name)?, &[])?;
        Self::with(a, w, name, Sim::new(desc, &soil(w), w.rng.0)?)
    }
    fn with(a: &Assets, w: &World, name: &str, sim: Sim) -> Result<Self> {
        let looks = Looks::new(&sim, &|n| a.models.contains_key(n)).with_context(|| format!("sims/{name}.toml"))?;
        let mut l = Self {
            name: name.into(),
            paint: paint::Paint::new(&sim),
            sim,
            looks,
            bridges: Default::default(),
            solid: Default::default(),
            colors: None,
            colored: Default::default(),
            lines: vec![],
            show: None,
            marked: vec![],
            ghost: None,
            turn: Default::default(),
            far: Default::default(),
            moved: 0.0,
        };
        l.bridges.fit(&l.sim, w);
        Ok(l)
    }
}
fn soil(w: &World) -> Soil {
    Soil { height: w.height.clone(), water: w.water.clone() }
}
impl World {
    /// Die Simulation der Szene aufbauen
    pub(crate) fn plan_sim(&mut self, a: &Assets) -> Result<()> {
        if let Some(mut old) = self.sim.take() {
            old.solid.clear(self);
        }
        let Some(n) = self.scene.sim.clone() else { return Ok(()) };
        let l = Living::new(a, self, &n).with_context(|| format!("simulation '{n}'"))?;
        self.enter_sim(a, l)
    }
    /// Seine Häuser fest machen und es zur Simulation der Szene erklären
    fn enter_sim(&mut self, a: &Assets, mut l: Living) -> Result<()> {
        for m in l.walls() {
            if !self.phys.has_mesh(&m) {
                self.phys.meshes.entry(m.clone()).or_default().tri = Some(a.solid(&m)?);
            }
        }
        l.settle(self);
        self.sim = Some(Box::new(l));
        Ok(())
    }
    /// Dateien neu lesen und mit dem weiterlaufen, was gerade ist
    pub fn reload_sim(&mut self, a: &Assets) -> Result<()> {
        let (Some(n), Some(l)) = (self.scene.sim.clone(), &self.sim) else { return self.plan_sim(a) };
        if n != l.name {
            return self.plan_sim(a);
        }
        let desc = SimDesc::read(&files(a, &n)?, &[])?;
        let sim = Sim::load(desc, &soil(self), &l.sim.save()?)?;
        let new = Living::with(a, self, &n, sim)?;
        if let Some(mut old) = self.sim.take() {
            old.solid.clear(self);
        }
        self.enter_sim(a, new)
    }
    /// Ein Bild Spielzeit
    pub(crate) fn step_sim(&mut self) {
        let Some(mut l) = self.sim.take() else { return };
        let wind = self.wind();
        l.sim.wind = Vec2::new(wind.x, wind.z) * 0.25;
        let before = l.sim.clock.tick as f32 + l.sim.clock.part();
        l.sim.advance(self.dt);
        l.moved = (l.sim.clock.tick as f32 + l.sim.clock.part() - before).max(0.0);
        l.bridges.fit(&l.sim, self);
        l.settle(self);
        let new = l.paint.as_mut().map_or(vec![], |p| p.fit(&l.sim));
        if let Some(p) = l.paint.as_ref().filter(|_| !new.is_empty()) {
            self.clear_plants(p, &new);
        }
        l.recolor(self.time);
        l.smoke(self);
        l.part_crowd(self);
        for e in l.sim.events.drain(..).collect::<Vec<_>>() {
            self.events.push(Event::Sim {
                kind: l.sim.stage.tables[e.table].name.clone(),
                id: code(e.table, e.id),
                pos: Vec3::new(e.x, self.ground(e.x, e.z), e.z),
                name: e.name,
                count: e.count as u32,
            });
        }
        self.sim = Some(l);
    }
}
impl World {
    /// Bewuchs weicht Straßen und Häusern und kommt wieder, wenn sie verschwinden
    fn clear_plants(&mut self, p: &paint::Paint, areas: &[(Vec2, Vec2)]) {
        let inside = |at: Vec2| areas.iter().any(|r| at.cmpge(r.0).all() && at.cmple(r.1).all());
        for f in &mut self.fields {
            let mut new = vec![];
            for (k, b) in f.blocks.iter().enumerate() {
                let (c, r) = (Vec2::new(b[0], b[2]), Vec2::splat(b[3]));
                if !areas.iter().any(|a| (c + r).cmpge(a.0).all() && (c - r).cmple(a.1).all()) {
                    continue;
                }
                for (i, s) in f.seeds.iter().enumerate().skip(k * BLOCK).take(BLOCK) {
                    let at = Vec2::new(s.pos[0], s.pos[2]);
                    if inside(at) && (p.at(at) > 0.4) != (s.scale > 0.0) {
                        new.push((i as u32, s.scale <= 0.0));
                    }
                }
            }
            if !new.is_empty() {
                Arc::make_mut(f).show(&new);
            }
        }
        for (a, b, _) in self.grown.clone() {
            let from = self.entities.partition_point(|e| e.id < a);
            let to = self.entities.partition_point(|e| e.id < b);
            for i in from..to {
                let e = &self.entities[i];
                let (at, was) = (Vec2::new(e.pos.x, e.pos.z), e.visible);
                if inside(at) && (p.at(at) > 0.4) != was {
                    self.entities[i].visible = !was;
                }
            }
        }
    }
}
impl Living {
    pub fn house_top(&self, w: &World, row: usize) -> Vec3 {
        let t = &self.sim.stage.tables[HOUSES];
        let (x, z) = (t.f(0)[row], t.f(1)[row]);
        Vec3::new(x, w.ground(x, z), z)
    }
}
impl Living {
    /// Ort eines Dings, bei Leuten auf dem Weg genau
    pub fn pos(&self, w: &World, table: usize, row: usize) -> Vec3 {
        let t = &self.sim.stage.tables[table];
        let walker = self.sim.town.as_ref().filter(|_| table == skald_sim::town::col::PEOPLE);
        let at = walker.and_then(|t| t.walker(&self.sim.stage, row, self.sim.clock.part())).map(|a| a.0);
        let at = at.unwrap_or_else(|| Vec2::new(t.f(0)[row], t.f(1)[row]));
        Vec3::new(at.x, w.ground(at.x, at.y), at.y)
    }
    /// Übersicht öffnen: eine Schicht oder eine der festen
    pub fn overlay(&mut self, what: Option<String>) -> Result<()> {
        if let Some(n) = &what {
            let s = &self.sim.desc;
            let fixed = ["mood", "traffic", "work", "zones", "value"];
            let supply = n.strip_prefix("supply:").is_some_and(|n| s.supply.contains_key(n));
            let all = || {
                let own = s.layer.keys().cloned().chain(s.supply.keys().map(|k| format!("supply:{k}")));
                fixed.iter().map(|f| f.to_string()).chain(own).collect::<Vec<_>>().join(", ")
            };
            ensure!(
                supply || fixed.contains(&&n[..]) || s.layer.contains_key(n),
                "there is no overlay '{n}'. Known: {}",
                all()
            );
        }
        self.show = what;
        Ok(())
    }
}
