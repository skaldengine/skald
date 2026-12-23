//! Wasser in der Welt: Wie hoch steht es hier, was schwimmt darin, was richtet das Schwimmende an?
use super::things::CHAR;
use super::{Event, World};
use crate::{
    basin::{Push, Surface},
    fx::FxDesc,
    phys::{BoatDesc, Wake},
};
use glam::{Vec2, Vec3};
use skald_render::{Hull, Tide};

/// Wucht, mit der eine Figur beim Waten Wasser verdrängt, je Quadratmeter Querschnitt
const WADE: f32 = 420.0;

impl World {
    /// Oberfläche des Wassers, das zu diesem Ort gehört. Bei mehreren übereinander die nächste über ihm.
    pub fn wet(&self, p: Vec3) -> Option<Surface> {
        if self.water.list.is_empty() {
            return None;
        }
        let mut s = self.pools.at(&self.water, p)?.1;
        if s.depth == f32::MAX {
            s.depth = s.y - self.ground(p.x, p.z);
        }
        (s.depth > 0.0).then_some(s)
    }
    /// Wie das Gewässer heißt, das zu diesem Ort gehört
    pub fn water_name(&self, p: Vec3) -> Option<&str> {
        self.pools.at(&self.water, p).map(|w| self.pools.list[w.0].name())
    }
    /// Boden oder Wasserspiegel, was höher liegt
    pub fn surface(&self, x: f32, z: f32) -> f32 {
        self.ground(x, z) + self.depth(x, z)
    }
    /// Wassertiefe über dem Boden, 0 = trocken
    pub fn depth(&self, x: f32, z: f32) -> f32 {
        let g = self.ground(x, z);
        self.wet(Vec3::new(x, g, z)).map_or(0.0, |w| (w.y - g).max(0.0))
    }
    pub(super) fn begin_water(&mut self) {
        self.pools.begin(&self.water, &mut self.phys, self.height.as_deref());
    }
    /// Einmal je Bild: Wasser fließen lassen, dann alles, was schwimmt
    pub(crate) fn tend_water_level(&mut self) {
        if self.water.list.is_empty() {
            self.phys.touched.clear();
            return;
        }
        let (time, eye) = (self.lead + self.time, self.eye(Vec3::ZERO));
        self.pools.step(&self.water, &mut self.phys, self.height.as_deref(), self.dt, time, eye);
        self.weigh_down();
        let mut out = Wake::default();
        {
            let Self { phys, pools, water, height, .. } = self;
            let moving = pools.any();
            phys.float(
                self.dt,
                &|p| {
                    let mut s = pools.at(water, p)?.1;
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
        self.drops.append(&mut out.drops);
        self.pools.pushes.append(&mut out.pushes);
        for (entity, pos, speed, size) in out.splashes {
            self.events.push(Event::Splash { entity, pos, speed, size });
            self.drops.push([pos.x, pos.z, (size * 1.2).clamp(0.1, 2.5), -0.02 * speed.min(8.0)]);
            self.burst(&spout(pos, speed, size), (40.0 * speed * size).min(260.0) as u32);
        }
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
