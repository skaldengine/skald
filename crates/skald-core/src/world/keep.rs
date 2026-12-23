//! Den Stand der Welt festhalten und zurückholen: Rechnen alle Mitspieler dasselbe Spiel, muss es ein paar Schritte
//! zurückkönnen. Teilchen, Klang und Oberfläche gehören nicht dazu, sie ändern nichts am Spiel. Gerechnetes Wasser,
//! nachgeladene Zonen und das Netz der Wege bleiben, wie sie sind.
use super::{Entity, Sight, World, Yard, scape::Rooted, things::touched, wreck::Wreck};
use crate::{
    ai, cars, flat,
    fx::Source,
    input::{Bits, Input},
    phys,
    scene::{FireDesc, Rng, weather::SkyDesc},
    soft::Cloth,
    weather::Weather,
    world::Moods,
};
use serde_json::{Map, Value};
use skald_render::{Camera, Env};
use std::collections::BTreeMap;

/// Womit die Runde begann. Was seitdem niemand anfasste, steht noch genauso da und wird nicht jedes Mal kopiert
pub struct Base {
    all: Vec<Entity>,
    next: u32,
}
impl Base {
    /// Wer sich von selbst bewegt oder seit Beginn der Runde angefasst wurde
    fn moves(&self, e: &Entity, touched: bool) -> bool {
        let busy = e.char.is_some() || e.attach.is_some() || e.rope.is_some() || e.boat.is_some();
        busy || touched || e.id >= self.next || e.body.as_ref().is_some_and(|b| b.mass > 0.0)
    }
    fn find(&self, id: u32) -> Option<&Entity> {
        self.all.binary_search_by_key(&id, |e| e.id).ok().map(|k| &self.all[k])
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
    things: Vec<Entity>,
    plain: Plain,
    phys: phys::Kept,
    sources: Vec<Source>,
    walk: ai::Walk,
    senses: ai::Senses,
    frame: u32,
    doors: Option<(Vec<ai::Door>, Vec<bool>)>,
    yard: Yard,
    wrecks: BTreeMap<u32, Wreck>,
    dents: BTreeMap<u32, Vec<f32>>,
    cloths: BTreeMap<u32, Cloth>,
    garage: Option<cars::Kept>,
    rooted: Option<Rooted>,
    /// Was Skripte und die Uhr an der Szene ändern
    scene: (Env, Option<SkyDesc>, Option<FireDesc>),
    flat: Option<flat::Kept>,
}
impl World {
    /// Ab hier wird festgehalten, wer sich ändert, und nichts hängt mehr davon ab, wohin die Kamera dieses Spielers sieht
    pub fn begin_round(&mut self) {
        self.entities.begin_round();
        self.base = Some(Box::new(Base { all: self.entities.to_vec(), next: self.next }));
    }
    /// Dinge, die heute anders dastehen können als zu Beginn der Runde. Ohne Runde: alle
    pub(super) fn moving(&self) -> impl Iterator<Item = &Entity> {
        let mut k = 0;
        std::iter::from_fn(move || {
            let i = self.next_moving(k)?;
            k = i + 1;
            Some(&self.entities[i])
        })
    }
    /// Das erste davon ab dieser Stelle
    fn next_moving(&self, mut from: usize) -> Option<usize> {
        let Some(b) = &self.base else { return (from < self.entities.len()).then_some(from) };
        loop {
            let i = self.entities.next_in_round(from)?;
            if b.moves(&self.entities[i], self.entities.touched_in_round(i)) {
                return Some(i);
            }
            from = i + 1;
        }
    }
    /// Von hier wird gemessen, was fern genug ist, um es grob zu rechnen. In einer Runde ist nichts fern
    pub(crate) fn eye(&self, p: glam::Vec3) -> glam::Vec3 {
        match &self.base {
            Some(_) => p,
            None if self.blind && !self.seen => p + glam::Vec3::Y * 1e5,
            None => self.eye_near(p),
        }
    }
    pub fn keep(&self) -> Kept {
        Kept {
            runs: self.entities.runs(),
            things: self.moving().cloned().collect(),
            plain: Plain::of(self),
            phys: self.phys.keep(),
            sources: self.fx.sources.clone(),
            walk: self.ai.walk.clone(),
            senses: self.ai.senses.clone(),
            frame: self.ai.frame,
            doors: self.ai.nav.as_ref().map(|n| (n.doors.clone(), n.shut.clone())),
            yard: self.yard.clone(),
            wrecks: self.wrecks.list.clone(),
            dents: self.wrecks.dents.clone(),
            cloths: self.cloths.list.clone(),
            garage: self.garage.as_ref().map(|g| g.keep()),
            rooted: self.scape.as_ref().map(|s| s.keep()),
            scene: (self.scene.env.clone(), self.scene.sky.clone(), self.scene.fire),
            flat: self.flat.as_ref().map(|p| p.keep()),
        }
    }
    /// Alle Dinge wie damals
    fn put_things(&mut self, k: &Kept) {
        if self.entities.runs() == k.runs {
            // Keines kam dazu, keines ging: nur zurückstellen, was sich bewegt
            let (mut lost, mut from) = (vec![], 0);
            while let Some(i) = self.next_moving(from) {
                from = i + 1;
                let id = self.entities[i].id;
                if k.things.binary_search_by_key(&id, |e| e.id).is_err() {
                    lost.push((i, id));
                }
            }
            for (i, id) in lost {
                if let Some(e) = self.base.as_ref().and_then(|b| b.find(id)) {
                    self.entities[i] = e.clone();
                }
            }
            for e in &k.things {
                if let Some(i) = self.entities.at(e.id) {
                    self.entities[i] = e.clone();
                }
            }
            return;
        }
        let mut now = self.entities.take().peekable();
        let mut kept = k.things.iter().peekable();
        let base = self.base.as_deref();
        for id in k.runs.iter().flat_map(|r| r.0..r.1) {
            while now.next_if(|x| x.0.id < id).is_some() {}
            let old = now.next_if(|x| x.0.id == id);
            if let Some(e) = kept.next_if(|e| e.id == id) {
                self.entities.push(e.clone());
            } else if let Some((e, m)) = old.filter(|(e, m)| base.is_none_or(|b| !b.moves(e, touched(*m)))) {
                self.entities.push_as(e, m);
            } else if let Some(e) = base.and_then(|b| b.find(id)) {
                // Damals hatte es noch niemand angefasst
                self.entities.push(e.clone());
            }
        }
    }
    pub fn go_back(&mut self, k: &Kept) {
        self.put_things(k);
        self.fx.go_back(k.sources.clone(), self.time - k.plain.time);
        k.plain.put(self);
        self.phys.go_back(&k.phys);
        (self.ai.walk, self.ai.senses, self.ai.frame) = (k.walk.clone(), k.senses.clone(), k.frame);
        if let (Some(n), Some((doors, shut))) = (&mut self.ai.nav, &k.doors) {
            (n.doors, n.shut) = (doors.clone(), shut.clone());
        }
        self.yard = Yard { sketch: self.yard.sketch, ..k.yard.clone() };
        (self.wrecks.list, self.wrecks.dents) = (k.wrecks.clone(), k.dents.clone());
        self.cloths.list = k.cloths.clone();
        if let (Some(g), Some(k)) = (&mut self.garage, &k.garage) {
            g.go_back(k, &mut self.audio);
        }
        if let (Some(s), Some(k)) = (&mut self.scape, &k.rooted) {
            s.go_back(k);
        }
        (self.scene.env, self.scene.sky, self.scene.fire) = k.scene.clone();
        if let (Some(p), Some(k)) = (&mut self.flat, &k.flat) {
            p.go_back(k);
        }
        self.events.clear();
        self.births.iter_mut().for_each(Vec::clear);
        (self.goto, self.prepare) = (None, None);
    }
}
