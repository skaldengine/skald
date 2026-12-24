//! Boden unter den Rädern: die gerechnete Straße, feste Dinge oder das Gelände, je nachdem, was oben liegt.
use super::soil::{Beds, Names};
use crate::{assets::Height, land::Country, phys::Phys};
use glam::{Vec3, Vec3Swizzles};
use skald_drive::{
    Ground, Spot,
    surface::bumps,
    track::{Damp, Road},
};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeSet,
};

pub struct Floor<'a> {
    /// Straße, die sich selbst trägt. Eine, die ein Land gebaut hat, gehört zu seinem Boden
    pub road: Option<&'a Road>,
    /// Wo entlang der Straße das letzte Rad stand, `NAN` am Anfang eines Bildes
    pub last: Cell<f32>,
    pub phys: &'a Phys,
    pub height: Option<&'a Height>,
    /// Nummern der Beläge fester Dinge
    pub known: &'a std::collections::BTreeMap<u32, u8>,
    /// Land unter allem und was über seine Böden schon gemerkt ist
    pub land: Option<&'a Country>,
    pub beds: &'a RefCell<Beds>,
    pub names: Names<'a>,
    /// Wie weit Schnee die Straße und das Gelände bedeckt, und seine Nummer
    pub snow: [f32; 2],
    pub white: u8,
    /// Dinge, deren Belag noch niemand nachgesehen hat
    pub asked: &'a RefCell<BTreeSet<u32>>,
    /// Liegt überhaupt etwas Festes in der Nähe?
    pub solid: bool,
    /// Nässe und stehendes Wasser
    pub wet: f32,
    pub puddles: f32,
    /// Wo sie trocken gefahren ist
    pub damp: Option<&'a Damp>,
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
    /// Wie viel vom Wasser die Reifen hier schon verdrängt haben. Nur gleich nach `cast_near` fragen, das weiß, wo
    fn driven(&self, p: Vec3) -> f32 {
        let (Some(d), Some(r), s) = (self.damp, self.road, self.last.get()) else { return 0.0 };
        if s.is_nan() {
            return 0.0;
        }
        let at = r.at(s);
        d.at(s, (p - at.p).xz().dot(at.right()))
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
        // Der Eingang einer Höhle ist ein Loch im Boden
        let p = from + dir * dist;
        ((0.0..=max).contains(&dist) && !h.open(p.x, p.z)).then_some(Spot {
            dist,
            normal,
            surface: self.names.soil,
            grip: 1.0,
            wet: 0.0,
            even: false,
            who: 0,
            vel: Vec3::ZERO,
        })
    }
    /// Was auf dem Boden liegt: der Belag des Landes, darüber Schnee
    fn cover(&self, b: &mut Spot, p: Vec3, road: bool) {
        if let Some(c) = self.land.filter(|_| !road) {
            let bed = self.beds.borrow_mut().at(c, self.height.and_then(|h| h.dug()), &self.names, p.xz());
            (b.surface, b.grip, b.even) = (bed.surface, bed.grip, bed.even);
        }
        let snow = self.snow[!road as usize];
        if snow >= 1.0 {
            (b.surface, b.grip) = (self.white, 1.0);
        } else if snow > 0.0 {
            b.grip *= 1.0 - 0.5 * snow;
        }
    }
}
impl Ground for Floor<'_> {
    fn cast(&self, from: Vec3, dir: Vec3, max: f32) -> Option<Spot> {
        let road = self.road.and_then(|r| r.cast_near(from, dir, max, &self.last));
        let mut best = road.or_else(|| self.terrain(from, dir, max));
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
        let p = from + dir * b.dist;
        if b.who == 0 {
            self.cover(&mut b, p, road.is_some());
        }
        b.wet = self.wetness(p);
        if b.who == 0 && road.is_some() {
            b.wet *= 1.0 - self.driven(p);
        }
        Some(b)
    }
}
