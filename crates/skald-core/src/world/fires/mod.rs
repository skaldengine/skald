mod heat;
mod look;
#[cfg(test)]
mod tests;

use super::{Entity, Event, World};
use crate::effects::Library;
use anyhow::{Context, Result};
use glam::{Quat, Vec3};
use serde::{Deserialize, Serialize};
use skald_render::{BurnDesc, MaterialDesc};
use std::{collections::BTreeMap, sync::Arc};

const BEAT: f32 = 0.1;
const MOST: usize = 256;

type Kinds = Arc<BTreeMap<String, BurnDesc>>;

#[derive(Default)]
pub struct Fires {
    kinds: Kinds,
    pub(super) list: BTreeMap<u32, Blaze>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Blaze {
    heat: f32,
    pub lit: bool,
    at: Vec3,
    reach: f32,
    pub power: f32,
    pub burnt: f32,
    was: [f32; 4],
    #[serde(skip)]
    effect: u32,
}
#[derive(Clone, Copy, Debug)]
struct Bulk {
    pos: Vec3,
    rot: Quat,
    mid: Vec3,
    half: Vec3,
}
impl Bulk {
    fn near(&self, p: Vec3) -> Vec3 {
        self.out(self.hold(self.rot.inverse() * (p - self.pos)))
    }
    fn hold(&self, p: Vec3) -> Vec3 {
        self.mid + (p - self.mid).clamp(-self.half, self.half)
    }
    fn out(&self, p: Vec3) -> Vec3 {
        self.pos + self.rot * p
    }
    fn far(&self, p: Vec3) -> f32 {
        ((p - self.mid).abs() + self.half).length()
    }
    fn face(&self) -> f32 {
        let h = self.half;
        8.0 * (h.x * h.y + h.y * h.z + h.z * h.x)
    }
}
impl Blaze {
    fn new(was: [f32; 4]) -> Self {
        Self { heat: 0.0, lit: false, at: Vec3::ZERO, reach: 0.0, power: 0.0, burnt: 0.0, was, effect: 0 }
    }
    pub fn is_sane(&self) -> bool {
        let part = |v: f32| (0.0..=1.0).contains(&v);
        let whole = self.at.is_finite() && self.was.iter().all(|v| v.is_finite());
        whole
            && self.reach >= 0.0
            && self.reach.is_finite()
            && [self.heat, self.power, self.burnt].into_iter().all(part)
    }
    fn heart(&self, b: &Bulk) -> Vec3 {
        b.hold(self.at + b.rot.inverse() * Vec3::Y * self.reach * 0.4)
    }
}

pub(super) fn kinds(mats: &[(String, MaterialDesc)], effects: &Library) -> Result<Kinds> {
    let mut all = BTreeMap::new();
    for (n, m) in mats {
        let Some(b) = &m.burns else { continue };
        b.check(n)?;
        effects.get(&b.effect).with_context(|| format!("Material '{n}': burns.effect"))?;
        all.insert(n.clone(), b.clone());
    }
    Ok(Arc::new(all))
}
impl Fires {
    pub(super) fn can_spread(&self) -> bool {
        !self.kinds.is_empty()
    }
    pub(super) fn new(kinds: Kinds) -> Self {
        Self { kinds, list: BTreeMap::new() }
    }
    pub(super) fn learn(&mut self, kinds: Kinds) {
        self.kinds = kinds;
    }
    pub fn get(&self, id: u32) -> Option<&Blaze> {
        self.list.get(&id)
    }
    pub(super) fn inherit(&mut self, old: &mut Self, from: u32, to: u32) {
        if let Some(b) = old.list.remove(&from) {
            self.list.insert(to, Blaze { effect: 0, ..b });
        }
    }
    pub fn put(&mut self, id: u32, b: Blaze) {
        self.list.insert(id, b);
    }
    pub fn lit(&self) -> usize {
        self.list.values().filter(|b| b.lit).count()
    }
}

impl World {
    fn fuel<'a>(&self, kinds: &'a Kinds, e: &Entity) -> Option<&'a BurnDesc> {
        let of = |m: &String| kinds.get(e.paint.as_ref().and_then(|p| p.get(m)).unwrap_or(m));
        self.materials_of(&e.model).iter().filter_map(of).min_by(|a, b| a.after.total_cmp(&b.after))
    }
    fn bulk_of(&self, e: &Entity) -> Option<Bulk> {
        self.bulk(e).map(|(mid, half)| Bulk { pos: e.pos, rot: e.rot, mid, half })
    }
    pub(crate) fn tend_fires(&mut self) {
        if self.fires.list.is_empty() && self.fires.kinds.is_empty() {
            return;
        }
        let beat = |t: f64| (t / f64::from(BEAT)).floor();
        let n = (beat(self.time) - beat(self.time - f64::from(self.dt))) as f32;
        if n >= 1.0 {
            self.burn(n * BEAT);
            self.spread_heat(n * BEAT);
        }
    }
    pub fn ignite(&mut self, id: u32, at: Option<Vec3>) -> bool {
        if self.is_flat() {
            return false;
        }
        let Some(b) = self.get(id).and_then(|e| self.bulk_of(e)) else { return false };
        let at = b.near(at.unwrap_or(b.out(b.mid) - Vec3::Y * 1e3));
        match self.fires.list.get(&id) {
            Some(x) if x.lit => true,
            Some(x) if x.burnt >= 1.0 => false,
            _ => self.catch(id, at, 0),
        }
    }
    fn catch(&mut self, id: u32, at: Vec3, by: u32) -> bool {
        if self.fires.lit() >= MOST || self.is_under(at) {
            return false;
        }
        let Some(e) = self.get(id) else { return false };
        let (from, tint) = (e.rot.inverse() * (at - e.pos), e.tint);
        let b = self.fires.list.entry(id).or_insert_with(|| Blaze::new(tint));
        if b.burnt <= 0.0 {
            b.was = tint;
        }
        (b.lit, b.heat, b.at, b.reach, b.power) = (true, 1.0, from, 0.08, 0.15);
        self.tell_fire("ignite", id, by, at);
        true
    }
    fn is_under(&self, p: Vec3) -> bool {
        self.wet(p).is_some_and(|w| w.y > p.y)
    }
    fn drowns(&self, b: &Bulk, heart: Vec3) -> f32 {
        if self.is_under(heart) {
            return 3.0;
        }
        let falls = self.falls();
        if falls > 0.2 && self.sees_sky(b) { falls * 0.1 - 0.02 } else { 0.0 }
    }
    fn falls(&self) -> f32 {
        let n = &self.weather.now;
        if self.scene.weather.is_some() { n.rain + n.hail * 0.4 } else { 0.0 }
    }
    fn sees_sky(&self, b: &Bulk) -> bool {
        let up = b.near(b.out(b.mid) + Vec3::Y * 1e3) + Vec3::Y * 0.1;
        self.phys.ray(up, Vec3::Y, 40.0, None).is_none()
    }
    fn tell_fire(&mut self, kind: &'static str, who: u32, by: u32, pos: Vec3) {
        let value = self.fires.list.get(&who).map_or(0.0, |b| b.burnt);
        self.events.push(Event::Note { kind, who, by, pos, name: String::new(), value });
    }
    fn burn(&mut self, dt: f32) {
        let kinds = self.fires.kinds.clone();
        let wind = self.wind().length();
        let lit: Vec<u32> = self.fires.list.iter().filter(|b| b.1.lit).map(|b| *b.0).collect();
        for id in lit {
            let found = self.get(id).and_then(|e| Some((self.bulk_of(e)?, self.fuel(&kinds, e).cloned())));
            let Some((bulk, desc)) = found else {
                let old = self.fires.list.remove(&id);
                self.stop_effect(old.map_or(0, |b| b.effect));
                continue;
            };
            let desc = desc.unwrap_or_default();
            let Some(mut b) = self.fires.list.get(&id).cloned() else { continue };
            let heart = bulk.out(b.heart(&bulk));
            let drowns = self.drowns(&bulk, heart);
            if drowns > 0.0 {
                b.power -= drowns * dt;
            } else {
                let to = ((1.0 - b.burnt) / 0.25).clamp(0.15, 1.0);
                b.power += (to - b.power).clamp(-0.5 * dt, 0.4 * dt);
            }
            b.reach += desc.spread * b.power.max(0.0) * (1.0 + 0.06 * wind) * dt;
            b.burnt += dt / desc.seconds * (b.reach / bulk.far(b.at)).min(1.0);
            if b.power > 0.0 && b.burnt < 1.0 {
                self.show_fire(id, &mut b, &bulk, &desc);
                self.fires.list.insert(id, b);
                continue;
            }
            self.stop_effect(b.effect);
            let gone = b.burnt >= 1.0;
            (b.lit, b.heat, b.power, b.effect, b.burnt) = (false, 0.0, 0.0, 0, b.burnt.min(1.0));
            self.blacken(id, &b, &desc);
            self.fires.list.insert(id, b);
            if gone {
                self.fall_to_ash(id, &desc);
            }
            self.tell_fire(if gone { "burnt" } else { "doused" }, id, 0, heart);
        }
    }
    pub fn quench(&mut self, p: Vec3, radius: f32, much: f32) -> u32 {
        let near = |id: &u32| {
            let b = self.bulk_of(self.get(*id)?)?;
            let x = self.fires.list.get(id)?;
            let at = if x.lit { b.out(x.heart(&b)) } else { b.near(p) };
            let away = (p.distance(at) - x.reach).max(0.0).max(p.distance(b.near(p)));
            (away < radius).then(|| (*id, 1.0 - 0.7 * away / radius))
        };
        let hit: Vec<(u32, f32)> = self.fires.list.keys().filter_map(near).collect();
        let (mut out, much) = (0, much.max(0.0));
        for (id, k) in hit {
            let Some(b) = self.fires.list.get_mut(&id) else { continue };
            b.heat = (b.heat - much * k).max(0.0);
            if b.lit {
                b.power -= much * k;
                out += (b.power <= 0.0) as u32;
                if b.power <= 0.0 {
                    self.put_out(id);
                }
            }
        }
        out
    }
    pub fn put_out(&mut self, id: u32) -> bool {
        let Some(b) = self.fires.list.get_mut(&id).filter(|b| b.lit) else { return false };
        let effect = std::mem::take(&mut b.effect);
        (b.lit, b.heat, b.power) = (false, 0.0, 0.0);
        self.stop_effect(effect);
        let at = self.get(id).map_or(Vec3::ZERO, |e| e.pos);
        self.tell_fire("doused", id, 0, at);
        true
    }
}
