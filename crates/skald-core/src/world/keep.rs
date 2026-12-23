//! Den Stand der Welt festhalten und zurückholen: Rechnen alle Mitspieler dasselbe Spiel, muss es ein paar Schritte
//! zurückkönnen. Teilchen, Klang und Oberfläche gehören nicht dazu, sie ändern nichts am Spiel. Gerechnetes Wasser,
//! nachgeladene Zonen und das Netz der Wege bleiben, wie sie sind.
use super::{Entity, Sight, World, Yard, wreck::Wreck};
use crate::{
    ai,
    apace::{CROWD, Later, both},
    fx::Emitter,
    input::{Bits, Input},
    phys,
    scene::Rng,
    soft::Cloth,
    weather::Weather,
    world::Moods,
};
use rayon::prelude::*;
use serde_json::{Map, Value};
use skald_render::Camera;
use std::collections::{BTreeMap, BTreeSet};

/// Womit die Runde begann. Was seitdem niemand anfasste, steht noch genauso da und wird nicht jedes Mal kopiert
pub struct Base {
    all: Vec<Entity>,
    touched: BTreeSet<u32>,
    next: u32,
}
impl Base {
    pub fn touch(&mut self, id: u32) {
        self.touched.insert(id);
    }
    pub(super) fn moves(&self, e: &Entity) -> bool {
        let busy = e.char.is_some() || e.attach.is_some() || e.rope.is_some() || e.boat.is_some();
        busy || e.id >= self.next || e.body.as_ref().is_some_and(|b| b.mass > 0.0) || self.touched.contains(&e.id)
    }
    fn find(&self, id: u32) -> Option<&Entity> {
        self.all.binary_search_by_key(&id, |e| e.id).ok().map(|k| &self.all[k])
    }
}
/// Dinge kopieren, viele auf mehreren Kernen. Die Reihenfolge bleibt
fn copy(many: bool, all: &[&Entity]) -> Vec<Entity> {
    match many {
        true => all.par_iter().map(|e| (*e).clone()).collect(),
        false => all.iter().map(|e| (*e).clone()).collect(),
    }
}
/// Felder, die einfach kopiert werden
macro_rules! plain {
    ($($f:ident: $t:ty,)*) => {
        struct Plain { $($f: $t,)* }
        impl Plain {
            fn of(w: &World) -> Self {
                Self { $($f: w.$f.clone(),)* }
            }
            fn put(&self, w: &mut World) {
                $(w.$f = self.$f.clone();)*
            }
        }
    };
}
plain! {
    time: f32, dt: f32, cam: Camera, sight: Option<Sight>, moods: Moods, cut: bool, shake: f32, fade: f32, rng: Rng,
    drops: Vec<[f32; 4]>, input: Input, last_down: Bits, muted: Bits, time_scale: f32, hitstop: f32, lead: f32,
    store: Map<String, Value>, next: u32, weather: Weather,
}
pub struct Kept {
    /// Nummern von … bis …, die es gab
    runs: Vec<(u32, u32)>,
    things: Later<Vec<Entity>>,
    plain: Plain,
    phys: phys::Kept,
    emitters: Vec<Emitter>,
    walk: ai::Walk,
    senses: ai::Senses,
    frame: u32,
    doors: Option<(Vec<ai::Door>, Vec<bool>)>,
    yard: Yard,
    wrecks: BTreeMap<u32, Wreck>,
    dents: BTreeMap<u32, Vec<f32>>,
    cloths: BTreeMap<u32, Cloth>,
}
impl World {
    /// Ab hier wird festgehalten, wer sich ändert, und nichts hängt mehr davon ab, wohin die Kamera dieses Spielers sieht
    pub fn begin_round(&mut self) {
        // Tuch, Trümmer und Wagen bewegen ihre Dinge selbst
        let wheels = self.yard.vehicles.iter().flat_map(|c| &c.wheels);
        let touched = self.cloths.list.keys().chain(self.wrecks.list.keys()).chain(wheels).copied().collect();
        self.base = Some(Box::new(Base { all: self.entities.clone(), touched, next: self.next }));
    }
    /// Dieses Ding ändert sich gleich, ohne dass `get_mut` davon weiß
    pub(super) fn touch(&mut self, id: u32) {
        if let Some(b) = &mut self.base {
            b.touch(id);
        }
    }
    /// Von hier wird gemessen, was fern genug ist, um es grob zu rechnen. In einer Runde ist nichts fern
    pub(crate) fn eye(&self, p: glam::Vec3) -> glam::Vec3 {
        match &self.base {
            Some(_) => p,
            None if self.blind => p + glam::Vec3::Y * 1e5,
            None => self.cam.pos,
        }
    }
    pub fn keep(&self) -> Kept {
        let mut runs: Vec<(u32, u32)> = vec![];
        for e in &self.entities {
            match runs.last_mut() {
                Some(r) if r.1 == e.id => r.1 += 1,
                _ => runs.push((e.id, e.id + 1)),
            }
        }
        let (all, base, p) = (&self.entities, self.base.as_deref(), &self.phys);
        let many = all.len() > CROWD;
        let moves = |e: &&Entity| base.is_none_or(|b| b.moves(e));
        let things = || copy(many, &all.iter().filter(moves).collect::<Vec<_>>());
        let (things, phys) = both(many, things, || p.keep());
        Kept {
            runs,
            things: Later::new(many, things),
            plain: Plain::of(self),
            phys,
            emitters: self.fx.emitters.clone(),
            walk: self.ai.walk.clone(),
            senses: self.ai.senses.clone(),
            frame: self.ai.frame,
            doors: self.ai.nav.as_ref().map(|n| (n.doors.clone(), n.shut.clone())),
            yard: self.yard.clone(),
            wrecks: self.wrecks.list.clone(),
            dents: self.wrecks.dents.clone(),
            cloths: self.cloths.list.clone(),
        }
    }
    pub fn go_back(&mut self, k: &Kept) {
        let many = self.entities.len().max(k.things.len()) > CROWD;
        let p = &mut self.phys;
        let things = || copy(many, &k.things.iter().collect::<Vec<_>>());
        let (things, ()) = both(many, things, || p.go_back(&k.phys));
        let mut kept = things.into_iter().peekable();
        let mut now = std::mem::take(&mut self.entities).into_iter().peekable();
        let mut gone = Later::new(many, vec![]);
        let base = self.base.as_deref();
        for id in k.runs.iter().flat_map(|r| r.0..r.1) {
            while let Some(e) = now.next_if(|e| e.id < id) {
                gone.push(e);
            }
            let old = now.next_if(|e| e.id == id);
            if let Some(e) = kept.next_if(|e| e.id == id) {
                self.entities.push(e);
                gone.extend(old);
            } else if let Some(e) = old.filter(|e| base.is_none_or(|b| !b.moves(e))) {
                self.entities.push(e);
            } else if let Some(e) = base.and_then(|b| b.find(id)) {
                // Damals hatte es noch niemand angefasst
                self.entities.push(e.clone());
            }
        }
        gone.extend(now);
        k.plain.put(self);
        self.fx.emitters = k.emitters.clone();
        (self.ai.walk, self.ai.senses, self.ai.frame) = (k.walk.clone(), k.senses.clone(), k.frame);
        if let (Some(n), Some((doors, shut))) = (&mut self.ai.nav, &k.doors) {
            (n.doors, n.shut) = (doors.clone(), shut.clone());
        }
        self.yard = Yard { sketch: self.yard.sketch, ..k.yard.clone() };
        (self.wrecks.list, self.wrecks.dents) = (k.wrecks.clone(), k.dents.clone());
        self.cloths.list = k.cloths.clone();
        self.events.clear();
        self.births.iter_mut().for_each(Vec::clear);
        (self.goto, self.prepare) = (None, None);
    }
}
