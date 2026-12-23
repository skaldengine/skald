//! `tape`: die letzten Sekunden von allem, was sich bewegt, als Haltungen. Kein zweites Spiel: Während eine alte Szene
//! zu sehen ist, geht das jetzige weiter. Beim Zeichnen tauschen Welt und Aufnahme kurz ihre Haltungen.
mod back;
mod keys;
mod ruin;
mod sheet;
mod show;

pub use back::Mark;
pub use show::{Play, Speed};

use crate::{
    fx::Fx,
    soft::Cloth,
    world::{Entity, World, Wreck},
};
use glam::{Quat, Vec3};
use keys::{Bone, Keys, Lay, Track, pack};
use ruin::Ruins;
use sheet::Sheets;
use std::collections::{BTreeMap, VecDeque};

/// Aufnahmen je Sekunde. Dazwischen wird überblendet
const RATE: f32 = 30.0;

#[derive(Clone)]
struct Fig {
    pos: Vec3,
    rot: Quat,
    yaw: f32,
    scale: Vec3,
    visible: bool,
    skin: Box<[Bone]>,
}
/// Eine Bemerkung im Band: Wenn die Vorführung dort ankommt, erfährt es das Skript wieder
struct Note {
    t: f32,
    name: String,
    data: serde_json::Value,
}
pub struct Reel {
    secs: f32,
    figs: BTreeMap<u32, VecDeque<(f32, Fig)>>,
    things: BTreeMap<u32, Track>,
    ruins: Ruins,
    sheets: Sheets,
    notes: VecDeque<Note>,
    /// Ab dieser Nummer kam alles erst während der Aufnahme
    first: u32,
    last: f32,
    /// Zeit der ersten Aufnahme
    since: f32,
    show: Option<Play>,
}
impl Reel {
    fn new(secs: f32, first: u32) -> Self {
        Self {
            secs,
            figs: BTreeMap::new(),
            things: BTreeMap::new(),
            ruins: Ruins::default(),
            sheets: Sheets::default(),
            notes: VecDeque::new(),
            first,
            last: f32::MIN,
            since: f32::MAX,
            show: None,
        }
    }
    /// Belegter Speicher in Byte
    pub fn bytes(&self) -> usize {
        let figs = self.figs.values().flatten().map(|f| size_of::<(f32, Fig)>() + size_of_val(&*f.1.skin));
        let things: usize = self.things.values().map(Track::bytes).sum();
        figs.sum::<usize>() + things + self.ruins.bytes() + self.sheets.bytes()
    }
    fn record(&mut self, now: f32, all: &[Entity], broken: &BTreeMap<u32, Wreck>, cloths: &BTreeMap<u32, Cloth>) {
        let old = now - self.secs - 1.0;
        for e in all {
            if let Some(c) = &e.char {
                let f = Fig {
                    pos: e.pos,
                    rot: e.rot,
                    yaw: c.yaw,
                    scale: e.scale,
                    visible: e.visible && e.dissolve < 1.0,
                    skin: pack(&c.anim.skin),
                };
                self.figs.entry(e.id).or_default().push_back((now, f));
            } else if e.held.is_none() {
                self.thing(now, e, broken.contains_key(&e.id));
            }
        }
        for q in self.figs.values_mut() {
            while q.get(1).is_some_and(|f| f.0 < old) {
                q.pop_front();
            }
        }
        self.figs.retain(|_, q| q.back().is_some_and(|f| f.0 > old));
        for (id, t) in &mut self.things {
            if t.gone.is_none() && all.binary_search_by_key(id, |e| e.id).is_err() {
                t.gone = Some(now);
            }
            t.keys.forget(old);
        }
        self.things.retain(|_, t| t.gone.is_none_or(|g| g > old));
        while self.notes.front().is_some_and(|n| n.t < old) {
            self.notes.pop_front();
        }
        self.ruins.record(now, self.last == f32::MIN, old, broken);
        self.sheets.record(now, old, cloths);
        (self.last, self.since) = (now, self.since.min(now));
    }
    /// Nur was sich bewegt, neu ist oder zerbrach, bekommt eine Spur, und nur bei Änderungen einen Eintrag
    fn thing(&mut self, now: f32, e: &Entity, broken: bool) {
        let lay = Lay { pos: e.pos, rot: e.rot, scale: e.scale, visible: e.visible && e.dissolve < 1.0 };
        if let Some(t) = self.things.get_mut(&e.id) {
            t.keys.add(now, lay);
        } else if e.id >= self.first || broken || e.prev != e.xform() {
            let mut keys = Keys::default();
            let born = e.id >= self.first;
            if !born {
                let (scale, rot, pos) = e.prev.to_scale_rotation_translation();
                keys.add(now - 1.0 / RATE, Lay { pos, rot, scale, visible: lay.visible });
            }
            keys.add(now, lay);
            let t = Track {
                model: e.model.clone(),
                glow: e.glow,
                tint: e.tint,
                born: born.then_some(now),
                gone: None,
                since: now,
                on: e.attach.as_ref().map_or(0, |a| a.parent),
                keys,
            };
            self.things.insert(e.id, t);
        }
    }
    fn fig(&self, id: u32, t: f32) -> Option<Fig> {
        let q = self.figs.get(&id)?;
        let k = q.partition_point(|f| f.0 <= t);
        let (a, b) = (q.get(k.saturating_sub(1))?, q.get(k).or(q.back())?);
        let u = if b.0 > a.0 { ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0) } else { 0.0 };
        // Wiedergekommen oder versetzt: nicht durch die Halle ziehen
        if b.1.pos.distance(a.1.pos) > 2.0 || a.1.visible != b.1.visible || a.1.skin.len() != b.1.skin.len() {
            return Some(if u < 0.999 { a.1.clone() } else { b.1.clone() });
        }
        Some(a.1.mix(&b.1, u))
    }
}
impl Fig {
    fn mix(&self, b: &Self, u: f32) -> Self {
        Self {
            pos: self.pos.lerp(b.pos, u),
            rot: self.rot.slerp(b.rot, u),
            yaw: self.yaw + ((b.yaw - self.yaw + 180.0).rem_euclid(360.0) - 180.0) * u,
            scale: self.scale.lerp(b.scale, u),
            visible: self.visible,
            skin: self.skin.iter().zip(&b.skin).map(|(a, b)| a.mix(b, u)).collect(),
        }
    }
}

impl World {
    /// So viele Sekunden behalten, 0 gibt alles wieder frei
    pub fn keep_tape(&mut self, secs: f32) {
        match &mut self.reel {
            _ if secs <= 0.0 => self.reel = None,
            Some(r) => r.secs = secs,
            None => self.reel = Some(Box::new(Reel::new(secs, self.edge()))),
        }
    }
    /// Am Ende eines Schritts: aufnehmen und die Vorführung weiterdrehen
    pub(crate) fn turn_reel(&mut self) {
        let Some(mut r) = self.reel.take() else { return };
        if self.time - r.last >= 1.0 / RATE - 1e-4 {
            r.record(self.time, &self.entities, &self.wrecks.list, &self.cloths.list);
        }
        if let Some(mut p) = r.show.take() {
            let was = p.at;
            let on = p.turn(self.time, self.dt);
            for n in r.notes.iter().filter(|n| n.t > was && n.t <= p.at) {
                self.events.push(crate::world::Event::Tape { name: n.name.clone(), data: n.data.clone() });
            }
            std::mem::swap(&mut self.fx, &mut p.fx);
            self.step_fx();
            std::mem::swap(&mut self.fx, &mut p.fx);
            if on {
                r.show = Some(p);
            } else {
                self.events.push(crate::world::Event::Tape { name: "end".into(), data: serde_json::Value::Null });
                self.cut = true;
            }
        }
        self.reel = Some(r);
    }
    pub fn note_tape(&mut self, name: String, data: serde_json::Value) {
        let t = self.time;
        if let Some(r) = &mut self.reel {
            r.notes.push_back(Note { t, name, data });
        }
    }
    /// Vorführung beginnen. Liegt der Anfang vor der Aufnahme, beginnt sie später. `hide`: Diese Figuren fehlen darin
    pub fn play_tape(&mut self, ago: f32, secs: f32, speed: Speed, hide: Vec<u32>) -> bool {
        let now = self.time;
        let Some(r) = &mut self.reel else { return false };
        let first = r.since.max(now - r.secs - 1.0).min(now);
        r.show = Some(Play::new((now - ago).max(first), secs, speed, hide));
        self.cut = true;
        true
    }
    pub fn stop_tape(&mut self) {
        if self.reel.as_mut().is_some_and(|r| r.show.take().is_some()) {
            self.cut = true;
        }
    }
    /// Was gerade vorgeführt wird, `None` in der Gegenwart
    pub fn tape_time(&self) -> Option<f32> {
        self.reel.as_ref().and_then(|r| r.show.as_ref()).map(|p| p.at)
    }
    /// Teilchen in die Vorführung statt in die Gegenwart: tauscht beide, `false` ohne Vorführung
    pub fn swap_fx(&mut self) -> bool {
        let Some(p) = self.reel.as_mut().and_then(|r| r.show.as_mut()) else { return false };
        std::mem::swap::<Fx>(&mut self.fx, &mut p.fx);
        true
    }
    /// Ort und Drehung einer Figur oder eines Dings zur Zeit `t`
    pub fn tape_pose(&self, id: u32, t: f32) -> Option<(Vec3, f32)> {
        let r = self.reel.as_ref()?;
        if let Some(q) = r.figs.get(&id) {
            let k = q.partition_point(|f| f.0 <= t);
            let (a, b) = (q.get(k.saturating_sub(1))?, q.get(k).or(q.back())?);
            let u = if b.0 > a.0 { ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0) } else { 0.0 };
            let far = a.1.pos.distance(b.1.pos) > 2.0;
            let turn = (b.1.yaw - a.1.yaw + 180.0).rem_euclid(360.0) - 180.0;
            let u = if far { 0.0 } else { u };
            return Some((a.1.pos.lerp(b.1.pos, u), a.1.yaw + turn * u));
        }
        let l = r.things.get(&id)?.keys.at(t)?;
        Some((l.pos, l.rot.to_euler(glam::EulerRot::YXZ).0.to_degrees()))
    }
}

#[cfg(test)]
mod tests;
