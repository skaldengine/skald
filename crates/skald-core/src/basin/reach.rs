use super::{Pool, Pools, Surface};
use crate::{assets::Height, phys::Water};
use glam::{Vec2, Vec3, Vec3Swizzles};
use skald_render::{WaterDesc, WaterSet};
use std::{collections::HashMap, sync::Arc};

const HIGH: f32 = 4.0;
const RIPPLE: f32 = 0.05;
const RIM: f32 = 5.0;
const BEND: f32 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bed {
    lo: Vec2,
    hi: Vec2,
    top: f32,
}
impl Bed {
    pub(super) fn of(d: &WaterDesc) -> Self {
        if d.path.is_empty() {
            let half = Vec2::from(d.size) * 0.5 + RIM;
            return Self { lo: d.pos.xz() - half, hi: d.pos.xz() + half, top: d.pos.y };
        }
        let at = |p: &[f32; 4]| Vec2::new(p[0], p[2]);
        let gap = d.path.windows(2).map(|p| at(&p[0]).distance(at(&p[1]))).fold(0.0, f32::max);
        let wide = d.path.iter().map(|p| p[3]).fold(0.0, f32::max);
        let (mut lo, mut hi, mut top) = (Vec2::MAX, Vec2::MIN, f32::MIN);
        for p in &d.path {
            (lo, hi, top) = (lo.min(at(p)), hi.max(at(p)), top.max(p[1]));
        }
        let rim = gap + wide + RIM;
        Self { lo: lo - rim, hi: hi + rim, top: top + BEND }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pond {
    bed: Bed,
    restless: bool,
}
impl Pond {
    fn holds(&self, p: Vec3) -> bool {
        let (at, b) = (p.xz(), &self.bed);
        at.cmpge(b.lo).all() && at.cmple(b.hi).all() && b.top >= p.y - HIGH
    }
}
#[derive(Default)]
struct Held {
    set: Option<Arc<WaterSet>>,
    height: Option<Arc<Height>>,
    eyes: Vec<Vec2>,
    common: bool,
    moving: bool,
}
impl Held {
    fn same(&self, o: &Self) -> bool {
        fn one<T>(a: &Option<Arc<T>>, b: &Option<Arc<T>>) -> bool {
            match (a, b) {
                (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                (a, b) => a.is_none() && b.is_none(),
            }
        }
        let flags = (self.common, self.moving) == (o.common, o.moving);
        flags && one(&self.set, &o.set) && one(&self.height, &o.height) && self.eyes == o.eyes
    }
}
#[derive(Clone, Copy)]
struct Dry {
    at: Vec3,
    ground: f32,
}
#[derive(Default)]
pub struct Reach {
    ponds: Vec<Pond>,
    held: Held,
    dry: HashMap<(u32, u32), Dry>,
}
impl Reach {
    #[cfg(test)]
    pub fn everywhere() -> Self {
        let bed = Bed { lo: Vec2::NEG_INFINITY, hi: Vec2::INFINITY, top: f32::INFINITY };
        Self { ponds: vec![Pond { bed, restless: true }], ..Self::default() }
    }
    pub fn trim(&mut self, bodies: usize) {
        if self.dry.len() > bodies * 2 + 64 {
            self.dry.clear();
        }
    }
    pub fn spans(&self, p: Vec3) -> bool {
        self.ponds.iter().any(|o| o.holds(p))
    }
    pub fn ask(&mut self, key: (u32, u32), p: Vec3, asleep: bool, water: &Water) -> Option<Surface> {
        if !self.spans(p) || asleep && self.stays_dry(key, p) {
            return None;
        }
        let s = water(p);
        if asleep && s.is_none_or(|s| s.y + RIPPLE < p.y - HIGH) {
            let ground = self.held.height.as_ref().map_or(0.0, |h| h.at(p.x, p.z));
            self.dry.insert(key, Dry { at: p, ground });
        }
        s.filter(|s| s.y >= p.y - HIGH)
    }
    fn stays_dry(&self, key: (u32, u32), p: Vec3) -> bool {
        let Some(d) = self.dry.get(&key).filter(|d| d.at == p) else { return false };
        let mut here = self.ponds.iter().filter(|o| o.holds(p));
        here.clone().all(|o| !o.restless) || here.all(|o| o.bed.top <= d.ground)
    }
}

impl Pool {
    fn pond(&self, sea: f32) -> Pond {
        let swell = self.swell.as_ref().map_or(0.0, |s| s.now.iter().map(|t| t.amp.abs()).sum::<f32>());
        let waves = if self.is_sea() { swell + sea } else { swell };
        let mut bed = Bed { top: self.bed.top + self.lift + waves + RIPPLE, ..self.bed };
        if let Some(g) = self.basin.as_ref().map(|b| &b.g) {
            let far = g.corner + Vec2::new(g.nx as f32, g.nz as f32) * g.cell;
            bed = Bed { lo: bed.lo.min(g.corner), hi: bed.hi.max(far), top: f32::INFINITY };
        }
        let restless = self.basin.is_some() || self.swell.is_some() || self.is_sea() || self.lift != self.goal;
        Pond { bed, restless }
    }
}
impl Pools {
    pub fn take_reach(&mut self, height: Option<&Arc<Height>>, eyes: &[Vec2], common: bool) -> Reach {
        let sea = self.sea.as_ref().map_or(0.0, |o| o.sea.most());
        let ponds: Vec<_> = self.land.iter().chain(&self.list).map(|p| p.pond(sea)).collect();
        let (set, height, moving) = (self.set.clone(), height.cloned(), self.moving());
        let held = Held { set, height, eyes: eyes.to_vec(), common, moving };
        let mut r = std::mem::take(&mut self.reach);
        let still = |all: &[Pond]| all.iter().filter(|o| !o.restless).copied().collect::<Vec<_>>();
        if !r.held.same(&held) || still(&r.ponds) != still(&ponds) {
            r.dry.clear();
        }
        (r.ponds, r.held) = (ponds, held);
        r
    }
    pub fn give_reach(&mut self, r: Reach) {
        self.reach = r;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phys::{Phys, Wake, tests::boxed};
    use glam::Quat;
    use skald_render::SeaDesc;
    use std::cell::Cell;

    const DT: f32 = 1.0 / 60.0;

    fn stairs() -> Arc<Height> {
        let y = (0..121 * 121).map(|k| if k / 121 >= 64 { 2.0 } else { -3.0 }).collect();
        Arc::new(Height::new(121, -60.0, 1.0, y))
    }
    fn shore(all: bool) -> ([usize; 2], Vec<Vec3>) {
        let mut phys = Phys::default();
        boxed(&mut phys, 1, Vec3::new(32.0, 1.0, 0.0), Vec3::new(27.0, 1.0, 40.0));
        let c = crate::scene::ColliderDesc { shape: "box".into(), size: vec![0.25; 3], ..Default::default() };
        for k in 0..18 {
            let x = [-10.0, 10.0, 45.0][k % 3];
            let at = Vec3::new(x, if x < 0.0 { 1.0 } else { 2.3 }, k as f32 * 1.5 - 12.0);
            phys.dynamic(10 + k as u32, &c, "", at, Quat::IDENTITY, Vec3::ONE, 40.0).unwrap();
        }
        let lake = WaterDesc { name: "lake".into(), pos: Vec3::Y, size: [40.0, 40.0], ..Default::default() };
        let (set, height) = (Arc::new(WaterSet::new(&[lake])), stairs());
        let mut p = Pools::default();
        p.begin(&set, &mut phys, Some(&height));
        let (mut asked, mut out, mut places) = ([0; 2], Wake::default(), vec![Vec3::ZERO; 18]);
        for k in 0..60 * 20 {
            if k == 60 * 10 {
                p.find("lake").unwrap().tide(2.6, 1.0);
            }
            let time = k as f32 * DT;
            p.step(&set, &mut phys, Some(&height), DT, time, Vec3::ZERO);
            let own = p.take_reach(Some(&height), &[], false);
            let mut reach = if all { Reach::everywhere() } else { own };
            let count = Cell::new(0);
            let water = |at: Vec3| {
                count.set(count.get() + (at.x > 5.0) as usize);
                let mut s = p.at(&set, at)?.1;
                s.depth = s.y - height.at(at.x, at.z);
                s.y += if p.moving() { 0.0 } else { 0.018 * (time * 1.3 + at.x * 0.6 + at.z * 0.4).sin() };
                (s.depth > 0.0).then_some(s)
            };
            phys.float(DT, &mut reach, &water, &mut out);
            p.give_reach(if all { Reach::default() } else { reach });
            match k / 60 {
                0 => asked[0] += count.get(),
                9 => asked[1] += count.get(),
                _ => {}
            }
            phys.step(DT, |id, at, _| places[id as usize - 10] = at);
        }
        (asked, places)
    }
    #[test]
    fn what_rests_on_land_or_lies_far_away_asks_no_water_until_it_rises() {
        let ((few, places), (many, before)) = (shore(false), shore(true));
        assert!(few[0] <= 360 && few[1] == 0, "{few:?} questions");
        assert_eq!(many, [720, 720]);
        assert_eq!(places, before);
        assert!(places[1].y > 2.5 && places[2].y < 2.3, "{places:?}");
    }
    #[test]
    fn no_wave_is_higher_than_the_reach_of_its_sea() {
        let sea = Some(SeaDesc { wind: Some(14.0), dir: Some(20.0), ..Default::default() });
        let set = Arc::new(WaterSet::new(&[WaterDesc { name: "sea".into(), sea, ..Default::default() }]));
        let mut p = Pools::default();
        p.feel(Vec2::ZERO, &Some(Arc::new(Height::none())));
        p.follow(&set);
        let mut most = f32::MIN;
        for t in 0..20 {
            p.rise(DT, t as f32 * 1.7);
            let r = p.take_reach(None, &[], false);
            for k in 0..200 {
                let at = Vec3::new(k as f32 * 3.7, 0.0, k as f32 * -2.3);
                let y = p.at(&set, at).unwrap().1.y;
                assert!(y <= r.ponds[0].bed.top, "{y} {:?}", r.ponds[0]);
                most = most.max(y);
            }
            assert!(r.ponds[0].bed.top < most.max(1.0) * 6.0, "{most} {:?}", r.ponds[0]);
            p.give_reach(r);
        }
        let hill = Arc::new(Height::new(2, -1.0, 2.0, vec![12.0; 4]));
        let mut r = p.take_reach(Some(&hill), &[], false);
        r.ponds[0].bed.top = 11.0;
        let asked = Cell::new(0);
        let water = |_: Vec3| -> Option<Surface> {
            asked.set(asked.get() + 1);
            None
        };
        let mut ask = |y: f32, asleep: bool| r.ask((1, 0), Vec3::Y * y, asleep, &water).is_some();
        assert!(!ask(12.5, true) && !ask(12.5, true) && !ask(40.0, false));
        assert_eq!(asked.get(), 1);
        assert!(!ask(12.4, true) && !ask(12.4, false));
        assert_eq!(asked.get(), 3);
        r.ponds[0].bed.top = 12.1;
        r.ask((1, 0), Vec3::Y * 12.4, true, &water);
        assert_eq!(asked.get(), 4, "the sea has grown over the ground");
    }
}
