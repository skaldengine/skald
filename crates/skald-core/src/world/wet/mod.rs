//! Wasser in der Welt: Wie hoch steht es hier, was schwimmt darin, was richtet das Schwimmende an?
mod sea;

use super::things::CHAR;
use super::{Event, Scape, World};
use crate::{
    basin::{Pools, Push, Surface, apart},
    fx::FxDesc,
    phys::{BoatDesc, Wake},
};
use glam::{Vec2, Vec3, Vec3Swizzles};
use skald_render::{Hull, Tide, WaterDesc, WaterSet};

/// Wucht, mit der eine Figur beim Waten Wasser verdrängt, je Quadratmeter Querschnitt
const WADE: f32 = 420.0;

/// Wo das Wasser steht: um die Kameras die Karte, weiter weg weiß es das Land selbst. Rechnen alle Mitspieler dasselbe
/// Spiel, gilt für seine Flüsse und Seen immer das Land, denn die Karte liegt bei jedem woanders
struct Level<'a> {
    pools: &'a Pools,
    set: &'a WaterSet,
    scape: Option<&'a Scape>,
    common: bool,
}
impl<'a> Level<'a> {
    /// Oberfläche, die zu diesem Ort gehört, und der Name des Gewässers
    fn at(&self, p: Vec3) -> Option<(Surface, &'a str)> {
        let (pools, set, at) = (self.pools, self.set, p.xz());
        let Some(s) = self.scape.filter(|s| s.country.waters.any()) else {
            return pools.at(set, p).map(|(k, w)| (w, pools.list[k].name()));
        };
        let twice = |d: &WaterDesc| self.common && d.land && (d.shore.is_some() || !d.path.is_empty());
        let map = pools.among(set, p, |d| !twice(d)).map(|(k, w)| (w, pools.list[k].name()));
        if !self.common && !s.is_far(at) && set.spans(at) {
            return map;
        }
        let land = s.country.waters.at(&s.country.land, p).map(|(w, k)| (pools.over(k, at, w), pools.land_name(k)));
        match (map, land) {
            (Some(a), Some(b)) => Some(if apart(b.0.y, p.y) < apart(a.0.y, p.y) { b } else { a }),
            (a, b) => a.or(b),
        }
    }
}

impl World {
    fn level(&self) -> Level<'_> {
        Level { pools: &self.pools, set: &self.water, scape: self.scape.as_deref(), common: self.base.is_some() }
    }
    /// Oberfläche des Wassers, das zu diesem Ort gehört. Bei mehreren übereinander die nächste über ihm.
    pub fn wet(&self, p: Vec3) -> Option<Surface> {
        let mut s = self.level().at(p)?.0;
        if s.depth == f32::MAX {
            s.depth = s.y - self.ground(p.x, p.z);
        }
        (s.depth > 0.0).then_some(s)
    }
    /// Wie das Gewässer heißt, das zu diesem Ort gehört
    pub fn water_name(&self, p: Vec3) -> Option<&str> {
        self.level().at(p).map(|w| w.1)
    }
    /// Boden oder Wasserspiegel, was höher liegt
    pub fn surface(&self, x: f32, z: f32) -> f32 {
        let g = self.ground(x, z);
        g + self.over(x, g, z)
    }
    /// Wassertiefe über dem Boden, 0 = trocken
    pub fn depth(&self, x: f32, z: f32) -> f32 {
        self.over(x, self.ground(x, z), z)
    }
    /// Dasselbe, wenn die Höhe `g` des Bodens schon bekannt ist: Auf einer Landschaft kostet sie mehr als alles andere
    fn over(&self, x: f32, g: f32, z: f32) -> f32 {
        let Some((s, _)) = self.level().at(Vec3::new(x, g, z)) else { return 0.0 };
        // Manche Gewässer kennen ihre Tiefe selbst und liegen trocken, wo sie null ist
        if s.depth > 0.0 { (s.y - g).max(0.0) } else { 0.0 }
    }
    pub(super) fn begin_water(&mut self) {
        self.feel_air();
        self.settle_pools();
        self.pools.begin(&self.water, &mut self.phys, self.height.as_deref());
    }
    /// Die Gewässer der Landschaft, auf der man steht
    pub(super) fn settle_pools(&mut self) {
        self.pools.settle(self.scape.iter().flat_map(|s| s.country.waters.every()));
    }
    /// Einmal je Bild: Wasser fließen lassen, dann alles, was schwimmt
    pub(crate) fn tend_water_level(&mut self) {
        if self.water.list.is_empty() && !self.scape.as_ref().is_some_and(|s| s.country.waters.any()) {
            self.phys.touched.clear();
            return;
        }
        let (time, eye) = (self.clock(), self.eye(Vec3::ZERO));
        self.feel_air();
        self.pools.step(&self.water, &mut self.phys, self.height.as_deref(), self.dt, time, eye);
        self.weigh_down();
        let mut out = Wake::default();
        let eyes = self.scape.as_ref().map_or(&[][..], |s| s.eyes());
        let mut reach = self.pools.take_reach(self.height.as_ref(), eyes, self.base.is_some());
        {
            let Self { phys, pools, water, height, scape, base, .. } = self;
            let moving = pools.moving();
            let level = Level { pools, set: water, scape: scape.as_deref(), common: base.is_some() };
            phys.float(
                self.dt,
                &mut reach,
                &|p| {
                    let mut s = level.at(p)?.0;
                    if s.depth == f32::MAX {
                        s.depth = s.y - height.as_ref().map_or(0.0, |h| h.at(p.x, p.z));
                    }
                    if !moving {
                        // Auch auf stillem Wasser liegt nichts ganz ruhig
                        s.y += 0.018 * (time * 1.3 + p.x * 0.6 + p.z * 0.4).sin();
                    }
                    (s.depth > 0.0).then_some(s)
                },
                &mut out,
            );
        }
        self.pools.give_reach(reach);
        let (wind, dt) = (self.wind(), self.dt);
        let Self { phys, yard, .. } = self;
        phys.blow_boats(dt, &|p| yard.air(wind, p));
        self.drops.append(&mut out.drops);
        self.pools.pushes.append(&mut out.pushes);
        for (entity, pos, speed, size) in out.splashes {
            self.plunge(entity, pos, speed, size);
        }
        self.tend_sea();
    }
    /// Etwas ist mit `speed` m/s ins Wasser gefallen
    pub(crate) fn plunge(&mut self, entity: u32, pos: Vec3, speed: f32, size: f32) {
        self.events.push(Event::Splash { entity, pos, speed, size });
        self.drops.push([pos.x, pos.z, (size * 1.2).clamp(0.1, 2.5), -0.02 * speed.min(8.0)]);
        self.puff(&spout(pos, speed, size), (40.0 * speed * size).min(260.0) as u32);
    }
    /// Bewegtes Wasser für das Bild, von `eye` aus gesehen
    pub(super) fn tide(&self, eye: Vec3) -> Option<Tide> {
        let mut t = self.pools.tide(Vec2::new(eye.x, eye.z))?;
        // Knapp über dem Wasser zählt auch: Dann schwappt es vor die Linse
        t.eye = self.pools.at(&self.water, eye).filter(|w| w.1.y > eye.y - 1.0).map(|w| (w.0, w.1.y));
        let hull = |(p, q, d): (Vec3, glam::Quat, &BoatDesc)| Hull::new(p + q * d.offset, q, d.size, d.bow);
        t.hulls = self.phys.boats().map(hull).collect();
        t.hulls.sort_by(|a, b| {
            let far = |h: &Hull| Vec3::from(h.pos).distance_squared(eye);
            far(a).total_cmp(&far(b))
        });
        t.hulls.truncate(8);
        Some(t)
    }
    /// Wer auf einem Boot steht, drückt es dort ein
    fn weigh_down(&mut self) {
        for e in self.entities.of(CHAR) {
            if let Some(c) = e.char.as_ref().filter(|c| c.grounded && c.stance.on != 0)
                && self.phys.helm(c.stance.on).is_some()
            {
                self.phys.load(c.stance.on, e.pos, Vec3::NEG_Y * (c.desc.weight * 9.81 * self.dt));
            }
        }
    }
    /// Eine watende Figur schiebt Wasser vor sich her
    pub(crate) fn wade_through(&mut self, p: Vec3, v: Vec3, r: f32, deep: f32) {
        if self.pools.any() && v.length() > 0.2 {
            let kick = Vec2::new(v.x, v.z) * (WADE * r * 2.0 * deep.min(1.6) * self.dt);
            self.pools.pushes.push(Push { pos: p + Vec3::Y * deep, radius: r * 1.8, kick, volume: 0.0 });
        }
    }
}
/// Kranz aus Tropfen um einen Aufschlag
fn spout(pos: Vec3, speed: f32, size: f32) -> FxDesc {
    FxDesc {
        pos,
        vel: Vec3::Y * (0.8 + speed * 0.45),
        spread: 0.6 + speed * 0.28 * size.min(1.5),
        size: 0.014 + 0.006 * size,
        grow: 0.8,
        life: 0.4 + speed * 0.09,
        drag: 0.5,
        gravity: 9.0,
        color: [1.0, 1.0, 1.0, 0.6],
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        assets::Assets,
        input::Input,
        scene::{ColliderDesc, EntityDesc, SceneDesc},
    };
    use std::sync::Arc;

    fn run(w: &mut World, seconds: usize) {
        for _ in 0..seconds * 60 {
            w.begin(Input { dt: 1.0 / 60.0, ..Default::default() });
            w.step();
        }
    }
    #[test]
    fn what_sleeps_in_a_folder_beside_a_lake_floats_once_the_folder_is_taken_into_it() {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 7).unwrap();
        let lake = WaterDesc { name: "lake".into(), pos: Vec3::Y, size: [20.0, 20.0], ..Default::default() };
        w.water = Arc::new(WaterSet::new(&[lake]));
        let mut spawn = |name: &str, z: f32| {
            let collider = Some(ColliderDesc { shape: "box".into(), size: vec![0.25; 3], ..Default::default() });
            let pos = Vec3::new(12.0, 0.3, z);
            w.spawn(&EntityDesc { name: name.into(), pos, mass: 40.0, collider, ..Default::default() }).unwrap()
        };
        let (free, inside) = (spawn("free", -3.0), spawn("inside", 3.0));
        let folder = w.add("folder", "");
        w.hang_in_place(inside, Some(folder)).unwrap();
        run(&mut w, 5);
        let high = |w: &World| [free, inside].map(|id| w.get(id).unwrap().pos.y);
        assert!(high(&w).iter().all(|y| (y - 0.25).abs() < 0.03), "{:?}", high(&w));
        for id in [free, folder] {
            w.teleport(id, |e, below| {
                e.pos = below.unwrap_or(e.pos - Vec3::X * 8.0);
                e.prev = e.xform();
            });
        }
        run(&mut w, 8);
        let y = high(&w);
        assert!((y[0] - y[1]).abs() < 0.05 && y.iter().all(|y| (0.95..1.25).contains(y)), "{y:?}");
        w.pools.find("lake").unwrap().tide(2.0, 1.0);
        run(&mut w, 8);
        assert!(high(&w).iter().all(|y| (1.95..2.25).contains(y)), "{:?}", high(&w));
    }
}
