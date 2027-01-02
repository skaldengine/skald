use super::sight::clear;
use crate::{weather::Day, world::World};
use glam::Vec3;
use std::{
    collections::{BTreeMap, HashMap},
    sync::atomic::Ordering::Relaxed,
};

#[derive(Clone, Default)]
pub(super) struct Lamps {
    time: Option<f64>,
    day: Day,
    list: Vec<(Vec3, f32, f32, Vec3, f32)>,
    known: BTreeMap<u32, (f64, Vec3, f32)>,
}
fn lum(c: Vec3) -> f32 {
    c.dot(Vec3::new(0.2126, 0.7152, 0.0722))
}
impl Lamps {
    pub fn at(&mut self, w: &World, p: Vec3, id: Option<u32>) -> f32 {
        w.asked.sensed.store(true, Relaxed);
        if !self.time.is_some_and(|t| (0.0..=0.1).contains(&(w.time - t))) {
            (self.time, self.day) = (Some(w.time), w.day());
            let edge = |c: Option<[f32; 2]>| c.map_or(-1.0, |c| c[1].to_radians().cos());
            let lamps = w.lights(&HashMap::new()).0.into_iter();
            self.list = lamps.map(|l| (l.pos, lum(l.color), l.range, l.dir, edge(l.cone))).collect();
            self.known.retain(|_, k| (0.0..5.0).contains(&(w.time - k.0)));
        }
        if let Some((t, at, l)) = id.and_then(|id| self.known.get(&id))
            && w.time - t < 0.12
            && at.distance(p) < 0.5
        {
            return *l;
        }
        let l = self.measure(w, p);
        if let Some(id) = id {
            self.known.insert(id, (w.time, p, l));
        }
        l
    }
    fn measure(&self, w: &World, p: Vec3) -> f32 {
        let day = &self.day;
        let mut sum = 0.7 * lum(day.sky);
        let part = w.scene.nav.as_ref().map_or(1.0, |n| n.sun);
        let sun = part * lum(day.sun);
        if sun > 1e-3 && day.to.y > 0.0 && w.phys.ray(p, day.to, 60.0, w.height.as_deref()).is_none() {
            sum += sun * 0.7;
        }
        for (at, power, range, dir, cone) in &self.list {
            let d = at.distance(p);
            if d >= *range {
                continue;
            }
            let edge = (1.0 - (d / range).powi(4)).max(0.0).powi(2);
            let mut e = power * edge / (d * d).max(0.25);
            if *cone > -1.0 && (p - *at).normalize_or_zero().dot(*dir) < *cone {
                e *= 0.05;
            }
            if e * day.exposure > 0.01 && clear(w, p, *at + (p - *at).normalize_or_zero() * 0.35) {
                sum += e;
            }
        }
        1.0 - (-2.2 * sum * day.exposure).exp()
    }
}
