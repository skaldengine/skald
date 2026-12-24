//! Häuser und Brücken als feste Körper, damit Figuren, das Netz der Wege und Blicke sie kennen. Leute und Karren der
//! Simulation gehen auf ihren Straßen und brauchen das nicht: Ohne Figuren in der Szene gibt es deshalb keine Körper.
use super::{Living, bridge::Bridges, code};
use crate::{
    phys::NOBODY,
    scene::ColliderDesc,
    world::{CHAR, World},
};
use glam::{Quat, Vec3};
use skald_sim::{
    Factory, Sim,
    desc::Solid,
    factory::col as part,
    table::{HEADING, X, Z},
    town::{Works, col::*},
};
use std::collections::BTreeMap;

/// Nummern der Körper: hinter denen aller Dinge, vor denen der Pflanzen
const COUNT: u32 = 0x2000_0000;
/// Was niedriger ist, ist ein Beet und kein Haus
const LOW: f32 = 0.4;
/// So tief steckt ein Haus im Boden, damit am Hang niemand darunter durchsieht
const DEEP: f32 = 1.5;
/// Dicke einer Fahrbahn
const DECK: f32 = 0.4;

#[derive(Default)]
pub(super) struct Solids {
    /// Haus und sein Körper
    houses: BTreeMap<u32, u32>,
    decks: Vec<u32>,
    /// Straßen und Häuser, für die das gilt
    seen: Option<(u32, u32)>,
    next: u32,
}
impl Solids {
    /// Nach jeder Änderung der Stadt. Kostet nichts, solange sich nichts ändert
    pub fn fit(&mut self, s: &Sim, b: &Bridges, w: &mut World) {
        if let Some(f) = &s.factory {
            return self.machines(s, f, w);
        }
        let Some(t) = &s.town else { return };
        let now = Some((t.roads.version, t.changed));
        if self.seen == now || (w.scene.nav.is_none() && w.entities.of(CHAR).next().is_none()) {
            return;
        }
        let roads = self.seen.map(|v| v.0) != Some(t.roads.version);
        self.seen = now;
        let h = &s.stage.tables[HOUSES];
        let old: Vec<u32> = self.houses.keys().copied().filter(|k| h.at(skald_sim::Id(*k)).is_none()).collect();
        for k in old {
            w.phys.remove(self.houses.remove(&k).unwrap());
        }
        for r in h.each() {
            let id = h.id(r).0;
            if self.houses.contains_key(&id) {
                continue;
            }
            let k = &t.list.works[h.u(KIND)[r] as usize];
            let Some(model) = k.desc.looks.get(h.u(LOOK)[r] as usize % k.desc.looks.len().max(1)) else { continue };
            let Some(d) = shape(k, model, w) else { continue };
            let (x, z) = (h.f(X)[r], h.f(Z)[r]);
            let at = Vec3::new(x, w.ground(x, z), z);
            if let Some(body) = self.put(w, &d, model, at, Quat::from_rotation_y(h.f(HEADING)[r].to_radians())) {
                self.houses.insert(id, body);
            }
        }
        if roads {
            self.decks.drain(..).for_each(|k| w.phys.remove(k));
            for (mid, turn, half) in b.decks(DECK) {
                let d = block(half.to_array(), Vec3::ZERO);
                let body = self.put(w, &d, "", mid, turn);
                self.decks.extend(body);
            }
        }
    }
    /// Maschinen und Lager einer Fabrik als Quader. Über Bänder, Rohre und Schienen steigt jeder hinweg
    fn machines(&mut self, s: &Sim, f: &Factory, w: &mut World) {
        let now = Some((0, f.changed));
        if self.seen == now || (w.scene.nav.is_none() && w.entities.of(CHAR).next().is_none()) {
            return;
        }
        self.seen = now;
        let t = &s.stage.tables[part::MACHINES];
        let old: Vec<u32> = self.houses.keys().copied().filter(|k| t.at(skald_sim::Id(*k)).is_none()).collect();
        for k in old {
            w.phys.remove(self.houses.remove(&k).unwrap());
        }
        for r in t.each() {
            let (id, p) = (t.id(r).0, &f.list.parts[t.u(part::KIND)[r] as usize]);
            let high = w.models.get(&p.desc.model).map_or(0.0, |m| m.max.y);
            if self.houses.contains_key(&id) || high < LOW {
                continue;
            }
            let half = Vec3::new(p.size[0] as f32, 0.0, p.size[1] as f32) * 0.5 * f.grid.g.cell;
            let (x, z, up) = (t.f(X)[r], t.f(Z)[r], (high + DEEP) * 0.5);
            let d = block([half.x, up, half.z], Vec3::Y * (high - DEEP) * 0.5);
            let at = Vec3::new(x, w.ground(x, z), z);
            let turn = Quat::from_rotation_y(t.f(HEADING)[r].to_radians());
            if let Some(body) = self.put(w, &d, &p.desc.model, at, turn) {
                self.houses.insert(id, body);
            }
        }
    }
    fn put(&mut self, w: &mut World, d: &ColliderDesc, model: &str, at: Vec3, turn: Quat) -> Option<u32> {
        let id = NOBODY + self.next;
        self.next = (self.next + 1) % COUNT;
        match w.phys.fixed(id, d, model, at, turn, Vec3::ONE) {
            Ok(()) => Some(id),
            Err(e) => {
                log::warn!("a building of the simulation has no body: {e:#}");
                None
            }
        }
    }
    /// Alles wegnehmen, das nächste `fit` stellt es neu hin
    pub fn clear(&mut self, w: &mut World) {
        std::mem::take(&mut self.houses).into_values().chain(self.decks.drain(..)).for_each(|k| w.phys.remove(k));
        self.seen = None;
    }
    fn house(&self, body: u32) -> Option<u32> {
        self.houses.iter().find(|h| *h.1 == body).map(|h| *h.0)
    }
}
fn block(half: [f32; 3], offset: Vec3) -> ColliderDesc {
    ColliderDesc { shape: "box".into(), size: half.into(), offset, ..Default::default() }
}
/// Körper eines Hauses. Ein Quader ist so groß wie das Modell, höchstens aber wie sein Platz: Dächer stehen über
fn shape(k: &Works, model: &str, w: &World) -> Option<ColliderDesc> {
    let m = w.models.get(model)?;
    if m.max.y < LOW {
        return None;
    }
    match k.desc.solid {
        Solid::None => None,
        Solid::Model => Some(ColliderDesc { shape: "mesh".into(), ..Default::default() }),
        Solid::Box => {
            let half = k.size() * 0.5;
            let lo = Vec3::new(m.min.x.max(-half.x), m.min.y.min(0.0) - DEEP, m.min.z.max(-half.y));
            let hi = Vec3::new(m.max.x.min(half.x), m.max.y, m.max.z.min(half.y));
            let size = (hi - lo) * 0.5;
            size.cmpgt(Vec3::splat(0.05)).all().then(|| block(size.to_array(), (lo + hi) * 0.5))
        }
    }
}
impl Living {
    /// Modelle, deren Dreiecke jemand als Wand braucht
    pub(super) fn walls(&self) -> Vec<String> {
        let all = self.sim.desc.building.values().filter(|b| b.solid == Solid::Model);
        let mut all: Vec<String> = all.flat_map(|b| b.looks.iter().cloned()).collect();
        all.sort_unstable();
        all.dedup();
        all
    }
    /// Kennung des Hauses, zu dem dieser Körper gehört
    pub fn house_of(&self, body: u32) -> Option<u64> {
        let table = if self.sim.factory.is_some() { part::MACHINES } else { HOUSES };
        Some(code(table, skald_sim::Id(self.solid.house(body)?)))
    }
    pub(super) fn settle(&mut self, w: &mut World) {
        self.solid.fit(&self.sim, &self.bridges, w);
    }
}
