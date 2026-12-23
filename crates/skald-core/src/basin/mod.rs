//! Wasser, das steigt, fällt und fließt: Gezeiten, Dünung und gerechnete Becken. Hier fragt das Spiel, wie hoch das
//! Wasser an einer Stelle steht. Ohne solches Wasser in der Szene kostet das nichts.
#[allow(clippy::module_inception)]
mod basin;
mod bed;
mod flow;
mod grid;
mod sea;
mod show;
mod spring;
#[cfg(test)]
mod tests;

pub use basin::{Basin, Push};
pub use grid::{DRY, Grid, Surface};
pub use spring::Spring;

use crate::{assets::Height, phys::Phys};
use glam::{Vec2, Vec3};
use skald_render::{Swell, WaterDesc, WaterSet};
use std::sync::Arc;

/// Was sich an einem Gewässer der Szene ändert
pub struct Pool {
    desc: WaterDesc,
    /// Stand des Spiegels gegenüber der Szene, sein Ziel und wie schnell er dorthin steigt, m/s
    pub lift: f32,
    goal: f32,
    pace: f32,
    /// Ziel für die Stärke der Dünung und wie schnell sie dorthin wächst
    rouse: (f32, f32),
    pub swell: Option<Swell>,
    pub basin: Option<Box<Basin>>,
}
#[derive(Default)]
pub struct Pools {
    /// In der Reihenfolge der Szene
    pub list: Vec<Pool>,
    set: Option<Arc<WaterSet>>,
    /// Hier hat sich etwas Festes bewegt, abgetastet wird es ein Bild später
    touched: Vec<(Vec3, Vec3)>,
    pub pushes: Vec<Push>,
}

impl Pool {
    fn new(d: &WaterDesc, all: &[WaterDesc]) -> Self {
        Self {
            desc: d.clone(),
            lift: 0.0,
            goal: 0.0,
            pace: 0.0,
            rouse: (1.0, 0.0),
            swell: d.swell.as_ref().and_then(Swell::new),
            basin: Basin::new(d, all).map(Box::new),
        }
    }
    pub fn name(&self) -> &str {
        &self.desc.name
    }
    /// Stand des Spiegels, bei einem Becken der des offenen Wassers
    pub fn level(&self) -> f32 {
        self.desc.pos.y + self.lift
    }
    /// Der Spiegel soll in `seconds` bei `y` stehen
    pub fn tide(&mut self, y: f32, seconds: f32) {
        self.goal = y - self.desc.pos.y;
        self.pace = (self.goal - self.lift).abs() / seconds.max(1e-3);
        if seconds <= 0.0 {
            self.lift = self.goal;
        }
    }
    /// Dünung in `seconds` auf das `k`-fache bringen. `false`: Es gibt keine
    pub fn rouse(&mut self, k: f32, seconds: f32) -> bool {
        let Some(s) = &self.swell else { return false };
        self.rouse = (k.clamp(0.0, 4.0), (k - s.gain).abs() / seconds.max(1e-3));
        true
    }
    fn covers(&self, p: Vec2) -> bool {
        let d = p - Vec2::new(self.desc.pos.x, self.desc.pos.z);
        self.desc.path.is_empty() && (d.abs() * 2.0).cmple(Vec2::from(self.desc.size)).all()
    }
    /// Spiegel eines Sees oder Meeres an dieser Stelle, wenn hier nichts gerechnet wird
    fn plain(&self, p: Vec2) -> Surface {
        let (mut y, mut flow, mut normal) = (self.level(), Vec3::ZERO, Vec3::Y);
        if let Some(s) = &self.swell {
            let (h, v) = s.at(p);
            let e = 0.5;
            let (dx, dz) = (s.at(p + Vec2::X * e).0 - h, s.at(p + Vec2::Y * e).0 - h);
            normal = Vec3::new(-dx, e, -dz).normalize();
            (y, flow) = (y + h, v);
        }
        Surface { y, depth: f32::MAX, flow, normal }
    }
    fn moves(&self) -> bool {
        self.lift != 0.0 || self.goal != 0.0 || self.swell.is_some() || self.basin.is_some()
    }
}

impl Pools {
    /// Gibt es hier Wasser, das nicht einfach stillsteht?
    pub fn any(&self) -> bool {
        self.list.iter().any(|p| p.moves())
    }
    pub fn find(&mut self, name: &str) -> Option<&mut Pool> {
        self.list.iter_mut().find(|p| p.desc.name == name)
    }
    pub fn names(&self) -> Vec<&str> {
        self.list.iter().map(|p| p.name()).filter(|n| !n.is_empty()).collect()
    }
    /// Andere Gewässer: Was es schon gab, behält seinen Stand.
    pub fn follow(&mut self, set: &Arc<WaterSet>) {
        if self.set.as_ref().is_some_and(|s| Arc::ptr_eq(s, set)) {
            return;
        }
        let mut old = std::mem::take(&mut self.list);
        for d in &set.list {
            let known = old.iter().position(|p| p.desc == *d);
            self.list.push(known.map_or_else(|| Pool::new(d, &set.list), |k| old.swap_remove(k)));
        }
        self.set = Some(set.clone());
    }
    /// Alle neuen Becken abtasten, vor dem ersten Bild einer Szene
    pub fn begin(&mut self, set: &Arc<WaterSet>, phys: &mut Phys, height: Option<&Height>) {
        self.follow(set);
        phys.touched.clear();
        for b in self.list.iter_mut().filter_map(|p| p.basin.as_mut()) {
            b.survey(phys, height, true);
        }
    }
    /// Ein Bild weiter. `time`: Uhr der Wellen, `eye`: Kamera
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
        for p in &mut self.list {
            let way = p.goal - p.lift;
            p.lift += way.clamp(-p.pace * dt, p.pace * dt);
            if let Some(s) = &mut p.swell {
                s.gain += (p.rouse.0 - s.gain).clamp(-p.rouse.1 * dt, p.rouse.1 * dt);
                s.at_time(time);
            }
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
            b.step(dt, level, p.swell.as_ref(), Vec2::new(eye.x, eye.z));
        }
    }
    /// Oberfläche, die zu diesem Ort gehört: die nächste darüber, sonst die nächste darunter. Dazu die Nummer des
    /// Gewässers. `None`: Hier ist es trocken.
    pub fn at(&self, set: &WaterSet, p: Vec3) -> Option<(usize, Surface)> {
        let at = Vec2::new(p.x, p.z);
        let mut best: Option<(f32, usize, Surface)> = None;
        let mut offer = |k: usize, s: Surface| {
            // Was knapp unter dem Ort liegt, kann ihn noch tragen
            let far = if s.y >= p.y - 1.0 { (s.y - p.y).abs() } else { 1e3 + p.y - s.y };
            if best.as_ref().is_none_or(|b| far < b.0) {
                best = Some((far, k, s));
            }
        };
        for (k, q) in self.list.iter().enumerate() {
            if let Some(b) = q.basin.as_ref().filter(|b| b.covers(at)) {
                if b.spans(p.y) {
                    b.surface(at).into_iter().for_each(|s| offer(k, s));
                }
            } else if q.covers(at) && q.desc.bottom.is_none_or(|y| p.y > y) && q.desc.top.is_none_or(|y| p.y < y) {
                offer(k, q.plain(at));
            }
        }
        if let Some((k, v)) = set.river(at) {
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
