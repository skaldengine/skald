use super::{
    meet::meet,
    soil::{Beds, Names},
};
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

const LAID: f32 = 0.002;

pub struct Floor<'a> {
    pub road: Option<&'a Road>,
    pub last: Cell<f32>,
    pub phys: &'a Phys,
    pub height: &'a Height,
    pub plain: bool,
    pub deep: bool,
    pub known: &'a std::collections::BTreeMap<u32, u8>,
    pub land: Option<&'a Country>,
    pub beds: &'a RefCell<Beds>,
    pub names: Names<'a>,
    pub snow: [f32; 2],
    pub white: u8,
    pub asked: &'a RefCell<BTreeSet<u32>>,
    pub solid: bool,
    pub wet: f32,
    pub puddles: f32,
    pub damp: Option<&'a Damp>,
}
pub fn is_deep(r: &Road) -> bool {
    r.list.iter().any(|s| s.p.y - s.half * s.bank.abs() < -LAID)
}
impl Floor<'_> {
    fn wetness(&self, p: Vec3) -> f32 {
        if self.puddles <= 0.0 {
            return self.wet;
        }
        let low = skald_drive::smooth(0.25, 0.7, bumps(p.x * 0.21, p.z * 0.21));
        self.wet + self.puddles * low * 2.2
    }
    fn driven(&self, p: Vec3) -> f32 {
        let (Some(d), Some(r), s) = (self.damp, self.road, self.last.get()) else { return 0.0 };
        if s.is_nan() {
            return 0.0;
        }
        let at = r.at(s);
        d.at(s, (p - at.p).xz().dot(at.right()))
    }
    fn over_road(&self, p: Vec3) -> bool {
        let last = Cell::new(self.last.get());
        self.road.is_some_and(|r| r.cast_near(p, Vec3::NEG_Y, f32::MAX, &last).is_some())
    }
    fn reach(&self, dir: Vec3, max: f32, road: bool, best: Option<&Spot>) -> f32 {
        match best {
            Some(b) if self.plain && !road => (b.dist + LAID / dir.y.abs()).min(max),
            Some(b) => b.dist,
            None => max,
        }
    }
    fn over_verge(&self, from: Vec3, dir: Vec3, road: &Spot) -> Option<Spot> {
        if !self.plain || self.deep {
            return None;
        }
        let soil = self.terrain(from, dir, road.dist - 2.0 * LAID / dir.y.abs())?;
        Some(Spot { surface: road.surface, ..soil })
    }
    fn terrain(&self, from: Vec3, dir: Vec3, max: f32) -> Option<Spot> {
        let h = self.height;
        if dir.y > -0.05 || from.y < h.at(from.x, from.z) || self.deep && self.over_road(from) {
            return None;
        }
        let (dist, normal) = meet(h, from, dir, max)?;
        let p = from + dir * dist;
        (!h.open(p.x, p.z)).then_some(Spot {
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
    fn cover(&self, b: &mut Spot, p: Vec3, road: bool) {
        if let Some(c) = self.land.filter(|_| !road) {
            let bed = self.beds.borrow_mut().at(c, self.height.dug(), &self.names, p.xz());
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
        let over = road.as_ref().and_then(|r| self.over_verge(from, dir, r));
        let on_road = road.is_some() && over.is_none();
        let mut best = over.or(road).or_else(|| self.terrain(from, dir, max));
        if self.solid
            && let Some((dist, normal, who)) =
                self.phys.wheel_ray(from, dir, self.reach(dir, max, on_road, best.as_ref()))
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
