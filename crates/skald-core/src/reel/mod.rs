//! `tape`: die letzten Sekunden von allem, was sich bewegt, als Haltungen. Kein zweites Spiel: Während eine alte Szene
//! zu sehen ist, geht das jetzige weiter. Beim Zeichnen tauschen Welt und Aufnahme kurz ihre Haltungen.
mod back;
mod keys;
mod ruin;
mod sheet;
mod show;
mod slit;
mod thing;

pub use back::Mark;
pub use show::{Play, Speed};

use crate::{
    fx::Fx,
    soft::Cloth,
    world::{Entity, World, Wrecks},
};
use glam::{Quat, Vec3};
use keys::{Bone, Track, pack};
use ruin::Ruins;
use sheet::Sheets;
use slit::Cracks;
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
    zero: f64,
    figs: BTreeMap<u32, VecDeque<(f32, Fig)>>,
    things: BTreeMap<u32, Track>,
    ruins: Ruins,
    cracks: Cracks,
    sheets: Sheets,
    notes: VecDeque<Note>,
    /// Ab dieser Nummer kam alles erst während der Aufnahme
    first: u32,
    last: f32,
    /// Zeit der ersten Aufnahme
    since: f32,
    /// Was bei der letzten Aufnahme nicht zu sehen war, aufsteigend. `None`: unbekannt
    hidden: Option<Vec<u32>>,
    show: Option<Play>,
}
impl Reel {
    fn new(secs: f32, first: u32, zero: f64) -> Self {
        Self {
            secs,
            zero,
            figs: BTreeMap::new(),
            things: BTreeMap::new(),
            ruins: Ruins::default(),
            cracks: Cracks::default(),
            sheets: Sheets::default(),
            notes: VecDeque::new(),
            first,
            last: f32::MIN,
            since: f32::MAX,
            hidden: None,
            show: None,
        }
    }
    /// Belegter Speicher in Byte
    pub fn bytes(&self) -> usize {
        let figs = self.figs.values().flatten().map(|f| size_of::<(f32, Fig)>() + size_of_val(&*f.1.skin));
        let things: usize = self.things.values().map(Track::bytes).sum();
        figs.sum::<usize>() + things + self.ruins.bytes() + self.cracks.bytes() + self.sheets.bytes()
    }
    pub fn clock(&self, time: f64) -> f32 {
        (time - self.zero) as f32
    }
    fn record(&mut self, now: f32, all: &[Entity], wrecks: &Wrecks, cloths: &BTreeMap<u32, Cloth>) {
        let (old, broken) = (now - self.secs - 1.0, &wrecks.list);
        let was = self.hidden.take();
        let (mut dark, mut hidden) = (was.iter().flatten().copied().peekable(), vec![]);
        for e in all {
            if let Some(c) = &e.char {
                let f = Fig {
                    pos: e.pos,
                    rot: e.rot,
                    yaw: c.yaw,
                    scale: e.scale,
                    visible: e.is_drawn() && e.dissolve < 1.0,
                    skin: pack(&c.anim.skin),
                };
                self.figs.entry(e.id).or_default().push_back((now, f));
            } else if e.held.is_none() {
                while dark.next_if(|id| *id < e.id).is_some() {}
                let shown = was.as_ref().map(|_| dark.next_if_eq(&e.id).is_none());
                self.thing(now, e, broken.contains_key(&e.id), shown);
                if !e.is_drawn() || e.dissolve >= 1.0 {
                    hidden.push(e.id);
                }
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
        self.hidden = Some(hidden);
        self.ruins.record(now, self.last == f32::MIN, old, broken);
        self.cracks.record(now, old, &wrecks.dents);
        self.sheets.record(now, old, cloths);
        (self.last, self.since) = (now, self.since.min(now));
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
            // Auch was keine Zahl ist: Damit würde nie etwas vergessen
            _ if secs.is_nan() || secs <= 0.0 => self.reel = None,
            Some(r) => r.secs = secs,
            None => self.reel = Some(Box::new(Reel::new(secs, self.edge(), self.time))),
        }
    }
    /// Am Ende eines Schritts: aufnehmen und die Vorführung weiterdrehen
    pub(crate) fn turn_reel(&mut self) {
        let Some(mut r) = self.reel.take() else { return };
        let now = r.clock(self.time);
        if now - r.last >= 1.0 / RATE - 1e-4 {
            r.record(now, &self.entities, &self.wrecks, &self.cloths.list);
        } else {
            r.glimpse(now, &self.entities);
        }
        if let Some(mut p) = r.show.take() {
            let was = p.at;
            let on = p.turn(now, self.dt);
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
        if let Some(r) = &mut self.reel {
            let t = r.clock(self.time);
            r.notes.push_back(Note { t, name, data });
        }
    }
    /// Vorführung beginnen. Liegt der Anfang vor der Aufnahme, beginnt sie später. `hide`: Diese Figuren fehlen darin
    pub fn play_tape(&mut self, ago: f32, secs: f32, speed: Speed, hide: Vec<u32>) -> bool {
        let Some(r) = &mut self.reel else { return false };
        let now = r.clock(self.time);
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
    /// Vor wie vielen Sekunden war, was gerade vorgeführt wird, `None` in der Gegenwart
    pub fn tape_ago(&self) -> Option<f32> {
        self.reel.as_ref().and_then(|r| Some(r.clock(self.time) - r.show.as_ref()?.at))
    }
    /// Teilchen in die Vorführung statt in die Gegenwart: tauscht beide, `false` ohne Vorführung
    pub fn swap_fx(&mut self) -> bool {
        let Some(p) = self.reel.as_mut().and_then(|r| r.show.as_mut()) else { return false };
        std::mem::swap::<Fx>(&mut self.fx, &mut p.fx);
        true
    }
    /// Ort und Drehung einer Figur oder eines Dings vor `ago` Sekunden
    pub fn tape_pose(&self, id: u32, ago: f32) -> Option<(Vec3, f32)> {
        let r = self.reel.as_ref()?;
        let t = r.clock(self.time) - ago;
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
