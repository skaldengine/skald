use super::{BEAT, Blaze, Bulk, World};
use crate::phys::Sight;
use glam::Vec3;

const WIDE: f32 = 15.0;
const COOL: f32 = 0.04;

pub(super) struct Flame {
    pub id: u32,
    pub bulk: Option<Bulk>,
    pub at: Vec3,
    pub reach: f32,
    pub long: f32,
    pub push: f32,
}
impl Flame {
    fn near(&self, p: Vec3) -> Vec3 {
        let p = self.bulk.map_or(p, |b| b.near(p));
        self.at + (p - self.at).clamp_length_max(self.reach)
    }
    pub fn warms(&self, b: &Bulk, wind: Vec3) -> Option<(f32, Vec3, Vec3)> {
        let mut q = b.near(self.at);
        let mut p = self.near(q);
        for _ in 0..2 {
            q = b.near(p);
            p = self.near(q);
        }
        let away = stretched(q - p, wind) / self.long;
        (away < 1.0).then_some((self.push * (1.0 - away), p, q))
    }
}
fn stretched(way: Vec3, wind: Vec3) -> f32 {
    let (dir, k) = (wind.with_y(0.0).normalize_or_zero(), 1.0 + (wind.length() * 0.12).min(2.0));
    let along = way.dot(dir);
    let longer = if along > 0.0 { 1.0 / k } else { k };
    let up = if way.y > 0.0 { 0.45 } else { 1.7 };
    (way.with_y(way.y * up) + dir * along * (longer - 1.0)).length()
}

impl World {
    fn flames(&self) -> Vec<Flame> {
        let kinds = &self.fires.kinds;
        let thing = |(id, b): (&u32, &Blaze)| {
            let e = self.get(*id).filter(|_| b.lit)?;
            let bulk = self.bulk_of(e)?;
            let heat = self.fuel(kinds, e).map_or(1.0, |d| d.heat);
            let size = b.reach.min(bulk.half.max_element() * 2.0).min(3.0);
            let long = (0.5 + 0.6 * size) * heat.sqrt() * b.power.max(0.1).sqrt();
            let at = bulk.out(b.heart(&bulk));
            Some(Flame { id: *id, bulk: Some(bulk), at, reach: b.reach, long, push: b.power * heat })
        };
        let mut all: Vec<Flame> = self.fires.list.iter().filter_map(thing).collect();
        let hot = |s: &&crate::fx::Source| s.effect.ignites > 0.0 && s.rate > 0.0 && !s.hidden && s.pos.is_finite();
        all.extend(self.fx.sources.iter().filter(hot).map(|s| Flame {
            id: s.follow.unwrap_or(0),
            bulk: None,
            at: s.pos,
            reach: 0.0,
            long: s.effect.ignites * s.scale,
            push: s.rate.min(2.0),
        }));
        all.retain(|f| f.long > 0.0);
        all
    }
    pub fn heat_at(&self, p: Vec3) -> f32 {
        let spot = Bulk { pos: p, rot: Default::default(), mid: Vec3::ZERO, half: Vec3::ZERO };
        let wind = self.wind();
        self.flames().iter().filter_map(|f| f.warms(&spot, wind)).map(|w| w.0).sum()
    }
    pub(super) fn spread_heat(&mut self, dt: f32) {
        let hot = if self.fires.kinds.is_empty() { vec![] } else { self.flames() };
        let near = self.heat_up(&hot, dt);
        self.fires.list.retain(|id, b| {
            if !b.lit && near.binary_search(id).is_err() {
                b.heat = (b.heat - COOL * dt).max(0.0);
            }
            b.lit || b.heat > 0.0 || b.burnt > 0.0
        });
    }
    pub fn scorch(&mut self, at: Vec3, radius: f32, seconds: f32) {
        if self.fires.kinds.is_empty() || radius <= 0.0 || !at.is_finite() || self.is_flat() {
            return;
        }
        let push = seconds / BEAT;
        self.heat_up(&[Flame { id: 0, bulk: None, at, reach: 0.0, long: radius, push }], BEAT);
    }
    fn heat_up(&mut self, hot: &[Flame], dt: f32) -> Vec<u32> {
        if hot.is_empty() {
            return vec![];
        }
        let (kinds, wind) = (self.fires.kinds.clone(), self.wind());
        let (mut lo, mut hi) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        for f in hot {
            let r = f.reach + f.long * 3.0 + WIDE;
            (lo, hi) = (lo.min(f.at - r), hi.max(f.at + r));
        }
        let carried = |e: &crate::world::Entity| {
            let by = e.attach.as_ref().and_then(|a| self.get(a.parent));
            e.held.is_some() || by.is_some_and(|p| p.char.is_some())
        };
        let mut new: Vec<(u32, f32, Vec3, u32)> = vec![];
        for e in self.entities.iter() {
            if !e.visible || e.char.is_some() || !(e.pos.cmpge(lo) & e.pos.cmple(hi)).all() {
                continue;
            }
            let Some(desc) = self.fuel(&kinds, e).filter(|_| !carried(e)) else { continue };
            if self.fires.list.get(&e.id).is_some_and(|b| b.lit || b.burnt >= 1.0) {
                continue;
            }
            let Some(bulk) = self.bulk_of(e) else { continue };
            let (mut sum, mut most) = (0.0, (0.0, Vec3::ZERO, 0));
            for f in hot.iter().filter(|f| f.id != e.id) {
                let felt = f.warms(&bulk, wind).filter(|w| self.is_open(w.1, w.2, [e.id, f.id]));
                let Some((w, _, q)) = felt else { continue };
                sum += w;
                if w > most.0 {
                    most = (w, q, f.id);
                }
            }
            if sum > 0.0 {
                let lot = 0.75 + 0.5 * (e.id as f32 * 0.618).fract();
                let wet = self.weather.wet;
                let damp = if wet > 0.05 && self.sees_sky(&bulk) { 1.0 + 4.0 * wet } else { 1.0 };
                new.push((e.id, sum * dt / (desc.after * lot * damp), most.1, most.2));
            }
        }
        for (id, warmer, at, by) in &new {
            let Some(tint) = self.get(*id).map(|e| e.tint) else { continue };
            let b = self.fires.list.entry(*id).or_insert_with(|| Blaze::new(tint));
            b.heat = (b.heat + warmer).min(1.0);
            if b.heat >= 1.0 {
                self.catch(*id, *at, *by);
            }
        }
        new.into_iter().map(|n| n.0).collect()
    }
    fn is_open(&self, p: Vec3, q: Vec3, both: [u32; 2]) -> bool {
        let way = p - q;
        let far = way.length();
        if far < 0.25 {
            return true;
        }
        let s = Sight { ignore: both[0], ..Default::default() };
        self.phys.look(q, way, far - 0.05, None, &s).is_none_or(|h| both[1] != 0 && h.entity == both[1])
    }
}
