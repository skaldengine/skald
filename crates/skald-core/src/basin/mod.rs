#[allow(clippy::module_inception)]
mod basin;
mod bed;
mod flow;
mod grid;
mod keep;
mod open;
mod reach;
mod sea;
mod show;
mod spring;
mod stand;
#[cfg(test)]
mod tests;

pub use basin::{Basin, Push};
pub use grid::{DRY, Grid, Surface};
pub use keep::Level;
pub use open::{Open, Wake};
pub use reach::Reach;
pub use spring::Spring;
pub use stand::Kept;

use crate::{assets::Height, phys::Phys};
use glam::{Vec2, Vec3};
use skald_render::{Swell, WaterDesc, WaterSet};
use std::{collections::BTreeMap, sync::Arc};

pub struct Pool {
    desc: WaterDesc,
    pub lift: f32,
    goal: f32,
    pace: f32,
    rouse: (f32, f32),
    pub swell: Option<Swell>,
    pub basin: Option<Box<Basin>>,
    copy: bool,
    bed: reach::Bed,
}
#[derive(Default)]
pub struct Pools {
    pub list: Vec<Pool>,
    land: Vec<Pool>,
    clock: f32,
    set: Option<Arc<WaterSet>>,
    pub sea: Option<Box<Open>>,
    air: Option<Vec2>,
    ground: Option<Arc<Height>>,
    plane: Arc<Height>,
    touched: Vec<(Vec3, Vec3)>,
    pub pushes: Vec<Push>,
    past: BTreeMap<String, Level>,
    reach: Reach,
}

impl Pool {
    fn new(d: &WaterDesc, all: &[WaterDesc]) -> Self {
        Self { basin: Basin::new(d, all).map(Box::new), ..Self::still(d) }
    }
    fn still(d: &WaterDesc) -> Self {
        Self {
            desc: d.clone(),
            lift: 0.0,
            goal: 0.0,
            pace: 0.0,
            rouse: (1.0, 0.0),
            swell: d.swell.as_ref().and_then(Swell::new),
            basin: None,
            copy: false,
            bed: reach::Bed::of(d),
        }
    }
    pub fn name(&self) -> &str {
        &self.desc.name
    }
    pub fn level(&self) -> f32 {
        self.desc.pos.y + self.lift
    }
    pub fn tide(&mut self, y: f32, seconds: f32) {
        self.goal = y - self.desc.pos.y;
        self.pace = (self.goal - self.lift).abs() / seconds.max(1e-3);
        if seconds <= 0.0 {
            self.lift = self.goal;
        }
    }
    pub fn rouse(&mut self, k: f32, seconds: f32) -> bool {
        let Some(s) = &self.swell else { return false };
        self.rouse = (k.clamp(0.0, 4.0), (k - s.gain).abs() / seconds.max(1e-3));
        true
    }
    fn covers(&self, p: Vec2) -> bool {
        let d = p - Vec2::new(self.desc.pos.x, self.desc.pos.z);
        self.desc.path.is_empty()
            && (d.abs() * 2.0).cmple(Vec2::from(self.desc.size)).all()
            && self.desc.shore.as_ref().is_none_or(|s| s.at(p) < s.margin())
    }
    fn plain(&self, p: Vec2, sea: Option<&Open>, ground: Option<&Height>) -> Surface {
        let (mut y, mut flow, mut normal) = (self.level(), Vec3::ZERO, Vec3::Y);
        if let Some(s) = &self.swell {
            let (h, v) = s.at(p);
            let e = 0.5;
            let (dx, dz) = (s.at(p + Vec2::X * e).0 - h, s.at(p + Vec2::Y * e).0 - h);
            normal = Vec3::new(-dx, e, -dz).normalize();
            (y, flow) = (y + h, v);
        }
        let s = Surface { y, depth: f32::MAX, flow, normal };
        sea.filter(|_| self.is_sea()).map_or(s, |o| o.lift(ground, p, s))
    }
    fn moves(&self) -> bool {
        self.lift != 0.0 || self.goal != 0.0 || self.swell.is_some() || self.basin.is_some() || self.is_sea()
    }
}

impl Pools {
    pub fn any(&self) -> bool {
        self.list.iter().any(|p| p.moves())
    }
    pub fn basin(&mut self, name: &str) -> Option<&mut Basin> {
        self.list.iter_mut().filter(|p| p.desc.name == name).find_map(|p| p.basin.as_deref_mut())
    }
    pub fn follow(&mut self, set: &Arc<WaterSet>) {
        if self.set.as_ref().is_some_and(|s| Arc::ptr_eq(s, set)) {
            return;
        }
        let mut old = std::mem::take(&mut self.list);
        for d in &set.list {
            let pool = match old.iter().position(|p| p.desc == *d) {
                Some(k) => old.swap_remove(k),
                None => {
                    let mut new = Pool::new(d, &set.list);
                    let same = self.land.iter().find(|o| o.follows(d));
                    new.copy = same.is_some();
                    if let Some(o) = same.or_else(|| old.iter().chain(&self.list).find(|o| o.follows(d))) {
                        new.resume(o);
                        if new.basin.is_some()
                            && let Some(l) = self.past.remove(&d.name)
                        {
                            new.put_rates(&l);
                        }
                    } else if let Some(l) = self.past.remove(&d.name) {
                        new.put_level(&l);
                    }
                    new
                }
            };
            self.list.push(pool);
        }
        self.set = Some(set.clone());
        self.find_sea();
    }
    pub fn begin(&mut self, set: &Arc<WaterSet>, phys: &mut Phys, height: Option<&Height>) {
        self.follow(set);
        phys.touched.clear();
        for b in self.list.iter_mut().filter_map(|p| p.basin.as_mut()) {
            b.survey(phys, height, true);
        }
    }
    pub fn step(
        &mut self,
        set: &Arc<WaterSet>,
        phys: &mut Phys,
        height: Option<&Height>,
        dt: f32,
        time: f32,
        eye: Vec3,
    ) {
        self.follow(set);
        let late = std::mem::replace(&mut self.touched, std::mem::take(&mut phys.touched));
        let pushes = std::mem::take(&mut self.pushes);
        self.rise(dt, time);
        let sea = self.sea.as_ref().map(|o| &o.sea);
        for p in &mut self.list {
            let level = p.level();
            let Some(b) = &mut p.basin else { continue };
            b.survey(phys, height, false);
            for (lo, hi) in &late {
                b.touch(phys, height, *lo, *hi);
            }
            for q in &pushes {
                if b.spans(q.pos.y) {
                    b.push(q);
                }
            }
            let sea = sea.filter(|_| p.desc.sea.is_some());
            b.step(dt, level, p.swell.as_ref(), sea, Vec2::new(eye.x, eye.z));
        }
    }
    pub fn at(&self, set: &WaterSet, p: Vec3) -> Option<(usize, Surface)> {
        self.among(set, p, |_| true)
    }
    pub fn among(&self, set: &WaterSet, p: Vec3, counts: impl Fn(&WaterDesc) -> bool) -> Option<(usize, Surface)> {
        let at = Vec2::new(p.x, p.z);
        let mut best: Option<(f32, usize, Surface)> = None;
        let mut offer = |k: usize, s: Surface| {
            let far = apart(s.y, p.y);
            if best.as_ref().is_none_or(|b| far < b.0) {
                best = Some((far, k, s));
            }
        };
        for (k, q) in self.list.iter().enumerate().filter(|q| counts(&q.1.desc)) {
            if let Some(b) = q.basin.as_ref().filter(|b| b.covers(at)) {
                if b.spans(p.y) {
                    b.surface(at).into_iter().for_each(|s| offer(k, s));
                }
            } else if q.covers(at) && q.desc.bottom.is_none_or(|y| p.y > y) && q.desc.top.is_none_or(|y| p.y < y) {
                offer(k, q.plain(at, self.sea.as_deref(), self.ground.as_deref()));
            }
        }
        if let Some((k, v)) = set.river(at).filter(|r| counts(&set.list[r.0])) {
            offer(
                k,
                Surface {
                    y: v.y + self.list.get(k).map_or(0.0, |q| q.lift),
                    depth: f32::MAX,
                    flow: Vec3::new(v.x, 0.0, v.z),
                    normal: Vec3::Y,
                },
            );
        }
        best.map(|b| (b.1, b.2))
    }
}
pub fn apart(y: f32, p: f32) -> f32 {
    if y >= p - 1.0 { (y - p).abs() } else { 1e3 + p - y }
}
