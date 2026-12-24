//! Stämme, gegen die man läuft und fährt: Körper gibt es nur um Figuren, Autos und lose Teile. Alles hängt allein davon
//! ab, wo die sind, nie von der Uhr, damit jeder Lauf gleich verläuft.
use super::{Scape, region::Place};
use crate::{
    scene::ColliderDesc,
    world::{CHAR, LOOSE, World},
};
use glam::{IVec2, Quat, Vec2, Vec3, Vec3Swizzles};
use std::{
    collections::{BTreeMap, HashSet},
    sync::Arc,
};

/// Kante eines Felds
const EDGE: f32 = 16.0;
/// So nah an einem Feld muss etwas sein, damit seine Stämme fest werden
const NEAR: f32 = 10.0;
/// So viele Sekunden sieht ein Auto voraus
const AHEAD: f32 = 0.4;
/// So viele Felder kommen in einem Bild dazu, und noch einmal so viele für jedes Auto
const PORTION: usize = 2;
/// Nummern der Stämme beginnen hinter denen aller Dinge
const FIRST: u32 = 0xC000_0000;

/// Gehört dieser Körper zu einer Pflanze?
pub(crate) fn is_plant(body: u32) -> bool {
    body >= FIRST
}
/// Ein Stamm ist eine Kapsel, ein Fels besteht aus seinen Dreiecken
pub(super) fn shape_of(k: &skald_land::desc::PlantDesc, mesh: bool, yaw: f32) -> (ColliderDesc, Quat) {
    let (shape, size) = if mesh { ("mesh", vec![]) } else { ("capsule", vec![k.collide, 1.2]) };
    let turn = if mesh { Quat::from_rotation_y(yaw.to_radians()) } else { Quat::IDENTITY };
    let material = if mesh { "stone" } else { "wood" }.into();
    (ColliderDesc { shape: shape.into(), size, material, ..Default::default() }, turn)
}
/// Stämme eines Felds: Pflanze und Körper
#[derive(Clone, Default)]
pub struct Cell {
    list: Vec<(u64, u32)>,
    /// Bild, in dem zuletzt jemand in der Nähe war
    seen: u32,
}
impl Cell {
    pub fn bodies(&self) -> impl Iterator<Item = u32> {
        self.list.iter().map(|t| t.1)
    }
    pub fn take(&mut self, plant: u64) -> Option<u32> {
        let k = self.list.iter().position(|t| t.0 == plant)?;
        Some(self.list.swap_remove(k).1)
    }
}
/// Was gerade fest dasteht und was gefällt ist, zum Zurückspulen. Die Körper selbst merkt sich die Physik
#[derive(Clone)]
pub struct Rooted {
    trunks: BTreeMap<(i32, i32), Cell>,
    felled: Arc<HashSet<u64>>,
    torn: Arc<HashSet<u64>>,
    fallen: Vec<(u32, f32)>,
    next: u32,
    tick: u32,
    /// In welchen Gegenden man ist und wann wieder nachgesehen wird
    places: Vec<Place>,
    region_tick: u32,
}
impl Scape {
    pub fn keep(&self) -> Rooted {
        Rooted {
            trunks: self.trunks.clone(),
            felled: self.felled.clone(),
            torn: self.torn.clone(),
            fallen: self.fallen.clone(),
            next: self.next,
            tick: self.tick,
            places: self.places.clone(),
            region_tick: self.region_tick,
        }
    }
    /// Zurück, und an welchen Stellen nun wieder eine Pflanze steht oder doch keine mehr
    pub fn go_back(&mut self, k: &Rooted) -> Vec<Vec3> {
        let k = k.clone();
        let mut spots = vec![];
        for (now, then) in [(&self.felled, &k.felled), (&self.torn, &k.torn)] {
            if Arc::ptr_eq(now, then) {
                continue;
            }
            let (land, flora) = (&self.country.land, &self.country.flora);
            let ids = now.symmetric_difference(then);
            spots.extend(ids.filter_map(|id| flora.plant(land, *id)).map(|p| p.pos));
        }
        (self.trunks, self.felled, self.torn, self.fallen) = (k.trunks, k.felled, k.torn, k.fallen);
        (self.next, self.tick) = (k.next, k.tick);
        (self.places, self.region_tick) = (k.places, k.region_tick);
        self.count_gone();
        spots
    }
    /// Pflanze, zu der dieser Körper gehört
    pub fn plant_of(&self, body: u32) -> Option<u64> {
        if !is_plant(body) {
            return None;
        }
        self.trunks.values().flat_map(|c| &c.list).find(|t| t.1 == body).map(|t| t.0)
    }
}
fn cells(p: Vec2) -> impl Iterator<Item = (i32, i32)> {
    let (a, b): (IVec2, IVec2) = (((p - NEAR) / EDGE).floor().as_ivec2(), ((p + NEAR) / EDGE).floor().as_ivec2());
    (a.y..=b.y).flat_map(move |z| (a.x..=b.x).map(move |x| (x, z)))
}

impl World {
    /// Einmal je Bild. `all`: gleich alles hinstellen
    pub(crate) fn tend_trunks(&mut self, all: bool) {
        self.tend_fallen();
        self.tend_room(all);
        let Some(mut s) = self.scape.take() else { return };
        if s.country.flora.kinds.iter().any(|k| k.desc.hard()) {
            self.trunks(&mut s, all);
        }
        self.scape = Some(s);
    }
    /// Hier wurde gebaut oder abgerissen: Die Stämme entstehen neu, wo noch welche stehen dürfen
    pub(crate) fn clear_trunks(&mut self, areas: &[(Vec2, Vec2)], paths: bool) {
        let Some(s) = self.scape.as_mut().filter(|s| s.country.flora.kinds.iter().any(|k| k.desc.hard())) else {
            return;
        };
        for (lo, hi) in areas {
            let (a, b) = ((*lo / EDGE).floor().as_ivec2(), (*hi / EDGE).floor().as_ivec2());
            let near: Vec<_> =
                s.trunks.keys().copied().filter(|c| c.0 >= a.x && c.0 <= b.x && c.1 >= a.y && c.1 <= b.y).collect();
            for t in near.iter().filter_map(|c| s.trunks.remove(c)).flat_map(|c| c.list) {
                self.phys.remove(t.1);
            }
            if let Some(n) = self.ai.nav.as_mut().filter(|_| paths) {
                n.regrow(Vec3::new(lo.x, -1e5, lo.y), Vec3::new(hi.x, 1e5, hi.y));
            }
        }
    }
    fn trunks(&mut self, s: &mut Scape, all: bool) {
        s.tick += 1;
        let loose =
            |e: &&crate::world::Entity| e.char.is_some() || e.body.as_ref().is_some_and(|b| b.on && b.mass > 0.0);
        let mut new: Vec<(i32, i32)> = vec![];
        let mut near = |p: Vec2| {
            for c in cells(p) {
                match s.trunks.get_mut(&c) {
                    Some(t) => t.seen = s.tick,
                    None if !new.contains(&c) => new.push(c),
                    None => {}
                }
            }
        };
        // Autos zuerst, sie sind schnell da
        let mut most = PORTION;
        for v in self.garage.iter().flat_map(|g| g.cars.values()) {
            let (at, way) = (v.car.s.pos.as_vec3().xz(), v.car.s.vel.xz() * AHEAD);
            let n = (way.length() / EDGE).ceil().min(16.0);
            (0..=n as u32).for_each(|k| near(at + way * (k as f32 / n.max(1.0))));
            most += PORTION;
        }
        self.entities.of(CHAR | LOOSE).filter(loose).for_each(|e| near(e.pos.xz()));
        for c in new.into_iter().take(if all { usize::MAX } else { most }) {
            let cell = self.sprout(s, c);
            s.trunks.insert(c, cell);
        }
        // Etwas später als nötig, damit niemand am Rand eines Felds ständig Stämme auf- und abbaut
        let old: Vec<_> = s.trunks.iter().filter(|c| c.1.seen + 120 < s.tick).map(|c| *c.0).collect();
        for c in old {
            for (_, id) in s.trunks.remove(&c).unwrap().list {
                self.phys.remove(id);
            }
        }
    }
    fn sprout(&mut self, s: &mut Scape, c: (i32, i32)) -> Cell {
        let lo = Vec2::new(c.0 as f32, c.1 as f32) * EDGE;
        let country = s.country.clone();
        let hard = |k: &skald_land::flora::Kind| k.desc.hard();
        let gone = s.gone.clone();
        let mut cell = Cell { list: vec![], seen: s.tick };
        for p in country.flora.some(&country.land, lo, lo + EDGE, &hard, &gone) {
            let k = &country.flora.kinds[p.kind as usize].desc;
            if !self.may_grow(p.pos.xz(), k.berth()) {
                continue;
            }
            let model = &k.models[p.model as usize];
            let mesh = k.mesh && self.phys.has_mesh(model);
            let (d, turn) = shape_of(k, mesh, p.yaw);
            let id = FIRST + s.next;
            s.next = (s.next + 1) % 0x3FFF_FFFF;
            if self.phys.fixed(id, &d, model, p.pos, turn, p.size()).is_ok() {
                cell.list.push((p.id, id));
            }
        }
        cell
    }
}
