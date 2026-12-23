//! Boden unter den Rädern: die gerechnete Straße, feste Dinge oder das Gelände, je nachdem, was oben liegt.
use super::turf::Turf;
use crate::{assets::Height, phys::Phys};
use glam::Vec3;
use skald_drive::{Ground, Spot, surface::bumps, track::Road};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeSet,
};

pub struct Floor<'a> {
    pub road: Option<&'a Road>,
    /// Wo entlang der Straße das letzte Rad stand, `NAN` am Anfang eines Bildes
    pub last: Cell<f32>,
    pub phys: &'a Phys,
    pub height: Option<&'a Height>,
    /// Nummern der Beläge fester Dinge und des Geländes
    pub known: &'a std::collections::BTreeMap<u32, u8>,
    pub turf: &'a Turf,
    /// Dinge, deren Belag noch niemand nachgesehen hat
    pub asked: &'a RefCell<BTreeSet<u32>>,
    /// Liegt überhaupt etwas Festes in der Nähe?
    pub solid: bool,
    /// Nässe und stehendes Wasser
    pub wet: f32,
    pub puddles: f32,
}
impl Floor<'_> {
    fn wetness(&self, p: Vec3) -> f32 {
        if self.puddles <= 0.0 {
            return self.wet;
        }
        // Pfützen sammeln sich in Mulden: dieselben Stellen in jeder Runde
        let low = skald_drive::smooth(0.25, 0.7, bumps(p.x * 0.21, p.z * 0.21));
        self.wet + self.puddles * low * 2.2
    }
    fn terrain(&self, from: Vec3, dir: Vec3, max: f32) -> Option<Spot> {
        let h = self.height?;
        if dir.y > -0.05 || from.y < h.at(from.x, from.z) {
            return None;
        }
        let (mut dist, mut normal) = (0.0, Vec3::Y);
        for _ in 0..3 {
            let p = from + dir * dist;
            normal = h.normal(p.x, p.z);
            let lean = normal.dot(dir);
            if lean > -0.02 {
                return None;
            }
            let go = (h.at(p.x, p.z) - p.y) * normal.y / lean;
            dist += go;
            if go.abs() < 5e-4 {
                break;
            }
        }
        let p = from + dir * dist;
        // Über dem Eingang einer Höhle trägt nichts
        if !(0.0..=max).contains(&dist) || h.is_land() && h.open(p.x, p.z) {
            return None;
        }
        let (surface, grip) = self.turf.near(p);
        Some(Spot { dist, normal, surface, grip, wet: 0.0, even: false, who: 0, vel: Vec3::ZERO })
    }
}
impl Ground for Floor<'_> {
    fn cast(&self, from: Vec3, dir: Vec3, max: f32) -> Option<Spot> {
        let soil = self.road.and_then(|r| r.cast_near(from, dir, max, &self.last));
        let mut best = soil.or_else(|| self.terrain(from, dir, max));
        if self.solid
            && let Some((dist, normal, who)) = self.phys.wheel_ray(from, dir, best.map_or(max, |b| b.dist))
        {
            let surface = self.known.get(&who).copied().unwrap_or_else(|| {
                self.asked.borrow_mut().insert(who);
                0
            });
            let vel = self.phys.speed_of(who, from + dir * dist);
            best = Some(Spot { dist, normal, surface, grip: 1.0, wet: 0.0, even: false, who, vel });
        }
        let mut b = best?;
        b.wet = self.wetness(from + dir * b.dist);
        Some(b)
    }
}
