//! Den Stand der Welt festhalten und zurückholen: Rechnen alle Mitspieler dasselbe Spiel, muss es ein paar Schritte
//! zurückkönnen. Teilchen, Klang und Oberfläche gehören nicht dazu, sie ändern nichts am Spiel. Gerechnetes Wasser
//! und nachgeladene Zonen bleiben, wie sie sind.
use super::{
    CHAR, Entity, Sight, Tree, World, Yard,
    decals::Thrown,
    fires::Blaze,
    pair::Pair,
    scape::Rooted,
    things::{Things, touched},
    wreck::Wreck,
};
use crate::{
    ai,
    apace::{CROWD, Later, both},
    basin, cars, flat,
    fx::Source,
    input::{Bits, Input, SEATS},
    phys,
    scene::{FireDesc, Rng, weather::SkyDesc},
    soft::Cloth,
    weather::Weather,
    world::Moods,
};
use serde_json::{Map, Value};
use skald_render::{Camera, Env};
use skald_work::gather;
use std::collections::BTreeMap;

/// Womit die Runde begann. Was seitdem niemand anfasste, steht noch genauso da und wird nicht jedes Mal kopiert
pub struct Base {
    all: Vec<Entity>,
    next: u32,
    tree: Tree,
}
impl Base {
    /// Wer sich von selbst bewegt oder seit Beginn der Runde angefasst wurde
    fn moves(&self, e: &Entity, touched: bool) -> bool {
        let busy = e.char.is_some() || e.rope.is_some() || e.boat.is_some();
        busy || touched || e.id >= self.next || e.body.as_ref().is_some_and(|b| b.mass > 0.0)
    }
    fn find(&self, id: u32) -> Option<&Entity> {
        self.all.binary_search_by_key(&id, |e| e.id).ok().map(|k| &self.all[k])
    }
}
/// Dinge, die heute anders dastehen können als zu Beginn der Runde. Ohne Runde: alle
fn moving<'a>(all: &'a Things, base: Option<&'a Base>) -> impl Iterator<Item = &'a Entity> {
    let mut k = 0;
    std::iter::from_fn(move || {
        let i = next_moving(all, base, k)?;
        k = i + 1;
        Some(&all[i])
    })
}
/// Das erste davon ab dieser Stelle
fn next_moving(all: &Things, base: Option<&Base>, mut from: usize) -> Option<usize> {
    let Some(b) = base else { return (from < all.len()).then_some(from) };
    loop {
        let i = all.next_in_round(from)?;
        if b.moves(&all[i], all.touched_in_round(i)) {
            return Some(i);
        }
        from = i + 1;
    }
}
/// Dinge kopieren, viele auf mehreren Kernen. Die Reihenfolge bleibt
fn copy(many: bool, all: &[&Entity]) -> Vec<Entity> {
    match many {
        true => gather(all.len(), 64, |r, out| out.extend(all[r].iter().map(|e| (*e).clone()))),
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
    time: f64, dt: f32, cam: Camera, sight: Option<Sight>, moods: Moods, cut: bool, shake: f32, fade: f32, rng: Rng,
    drops: Vec<[f32; 4]>, input: Input, last_down: Bits, muted: Bits, time_scale: f32, hitstop: f32, lead: f64,
    store: Map<String, Value>, next: u32, weather: Weather, seat_last: [Bits; SEATS.len()],
}
pub struct Kept {
    /// Nummern von … bis …, die es gab
    runs: Vec<(u32, u32)>,
    tree: Option<Tree>,
    things: Later<Vec<Entity>>,
    plain: Plain,
    phys: phys::Kept,
    sources: Vec<Source>,
    decals: Thrown,
    walk: ai::Walk,
    senses: ai::Senses,
    frame: u32,
    nav: Option<ai::Mark>,
    yard: Yard,
    wrecks: BTreeMap<u32, Wreck>,
    dents: BTreeMap<u32, Vec<f32>>,
    pairs: Vec<Pair>,
    cloths: BTreeMap<u32, Cloth>,
    fires: BTreeMap<u32, Blaze>,
    garage: Option<cars::Kept>,
    reel: Option<crate::reel::Mark>,
    rooted: Option<Rooted>,
    dug: Option<std::sync::Arc<skald_land::Dug>>,
    water: basin::Kept,
    /// Was Skripte und die Uhr an der Szene ändern
    scene: (Env, Option<SkyDesc>, Option<FireDesc>),
    flat: Option<flat::Kept>,
}
impl World {
    /// Ab hier wird festgehalten, wer sich ändert, und nichts hängt mehr davon ab, wohin die Kamera dieses Spielers sieht
    pub fn begin_round(&mut self) {
        // Was am Netz der Wege noch fehlt, ist auf jedem Rechner etwas anderes
        self.settle_nav();
        self.entities.begin_round();
        self.phys.begin_round();
        self.base = Some(Box::new(Base { all: self.entities.to_vec(), next: self.next, tree: self.tree.clone() }));
        if self.ai.nav.as_ref().is_some_and(|n| n.travels()) {
            log::warn!(
                "the navigation mesh cannot travel in a game that rolls back: it stays where the figures began. Give \
                 [nav] an area in place of around"
            );
        }
    }
    /// Dinge, die heute anders dastehen können als zu Beginn der Runde. Ohne Runde: alle
    pub(super) fn moving(&self) -> impl Iterator<Item = &Entity> {
        moving(&self.entities, self.base.as_deref())
    }
    /// Von hier wird gemessen, was fern genug ist, um es grob zu rechnen. In einer Runde ist nichts fern
    pub(crate) fn eye(&self, p: glam::Vec3) -> glam::Vec3 {
        match &self.base {
            Some(_) => p,
            None if self.blind && !self.seen => p + glam::Vec3::Y * 1e5,
            None => self.eye_near(p),
        }
    }
    /// Hier ist man, wenn es für alle derselbe Ort sein muss: Wo die Kamera steht, ist in einer Runde bei jedem anders.
    /// Dann gilt die Figur, die es am längsten gibt
    pub(crate) fn common_eye(&self) -> glam::Vec3 {
        match &self.base {
            Some(_) => self.entities.of(CHAR).next().map_or(glam::Vec3::ZERO, |e| e.pos),
            None => self.cam.pos,
        }
    }
    fn tree_since(&self, base: Option<&Base>) -> Option<&Tree> {
        Some(&self.tree).filter(|t| base.is_none_or(|b| b.tree.changes() != t.changes()))
    }
    pub fn keep(&self) -> Kept {
        let (all, base, p) = (&self.entities, self.base.as_deref(), &self.phys);
        let many = all.len() > CROWD;
        let things = || copy(many, &moving(all, base).collect::<Vec<_>>());
        let (things, phys) = both(many, things, || p.keep());
        Kept {
            runs: all.runs(),
            tree: self.tree_since(base).cloned(),
            things: Later::new(many, things),
            plain: Plain::of(self),
            phys,
            sources: self.fx.sources.clone(),
            decals: self.decals.keep(),
            walk: self.ai.walk.clone(),
            senses: self.ai.senses.clone(),
            frame: self.ai.frame,
            nav: self.ai.nav.as_ref().map(|n| n.keep()),
            yard: self.yard.clone(),
            wrecks: self.wrecks.list.clone(),
            dents: self.wrecks.dents.clone(),
            pairs: self.pairs.now.clone(),
            cloths: self.cloths.list.clone(),
            fires: self.fires.list.clone(),
            garage: self.garage.as_ref().map(|g| g.keep()),
            reel: self.reel.as_ref().and_then(|r| r.mark()),
            rooted: self.scape.as_ref().map(|s| s.keep()),
            dug: self.dug().cloned(),
            water: self.pools.keep(),
            scene: (self.scene.env.clone(), self.scene.sky.clone(), self.scene.fire.clone()),
            flat: self.flat.as_ref().map(|p| p.keep()),
        }
    }
    /// Alle Dinge wie damals. `things` sind Abbilder derer, die sich bewegten
    fn put_things(&mut self, k: &Kept, things: Vec<Entity>, many: bool) {
        let mut gone = Later::new(many, vec![]);
        if self.entities.runs() == k.runs {
            // Keines kam dazu, keines ging: nur zurückstellen, was sich bewegt
            let (mut lost, mut from) = (vec![], 0);
            while let Some(i) = next_moving(&self.entities, self.base.as_deref(), from) {
                from = i + 1;
                let id = self.entities[i].id;
                if things.binary_search_by_key(&id, |e| e.id).is_err() {
                    lost.push((i, id));
                }
            }
            for (i, id) in lost {
                if let Some(e) = self.base.as_ref().and_then(|b| b.find(id)) {
                    self.entities.restore(i, e.clone());
                }
            }
            for e in things {
                if let Some(i) = self.entities.at(e.id) {
                    gone.push(self.entities.restore(i, e));
                }
            }
            return;
        }
        let mut kept = things.into_iter().peekable();
        let mut now = self.entities.take().peekable();
        let base = self.base.as_deref();
        for id in k.runs.iter().flat_map(|r| r.0..r.1) {
            while let Some(x) = now.next_if(|x| x.0.id < id) {
                gone.push(x.0);
            }
            let old = now.next_if(|x| x.0.id == id);
            if let Some(e) = kept.next_if(|e| e.id == id) {
                self.entities.push(e);
                gone.extend(old.map(|x| x.0));
            } else if let Some((e, m)) = old.filter(|(e, m)| base.is_none_or(|b| !b.moves(e, touched(*m)))) {
                self.entities.push_as(e, m);
            } else if let Some(e) = base.and_then(|b| b.find(id)) {
                // Damals hatte es noch niemand angefasst
                self.entities.push(e.clone());
            }
        }
        gone.extend(now.map(|x| x.0));
    }
    pub fn go_back(&mut self, k: &Kept) {
        let many = self.entities.len().max(k.things.len()) > CROWD;
        let p = &mut self.phys;
        let things = || copy(many, &k.things.iter().collect::<Vec<_>>());
        let (things, ()) = both(many, things, || p.go_back(&k.phys));
        self.put_things(k, things, many);
        if let Some(t) = &k.tree {
            self.tree.clone_from(t);
        } else if let Some(b) = self.base.as_ref().filter(|b| b.tree.changes() != self.tree.changes()) {
            self.tree.clone_from(&b.tree);
        }
        self.fx.go_back(k.sources.clone(), (self.time - k.plain.time) as f32);
        k.plain.put(self);
        self.decals.go_back(&k.decals);
        (self.ai.walk, self.ai.senses, self.ai.frame) = (k.walk.clone(), k.senses.clone(), k.frame);
        if let (Some(n), Some(k)) = (&mut self.ai.nav, &k.nav) {
            n.go_back(k);
        }
        self.yard = Yard { sketch: self.yard.sketch, ..k.yard.clone() };
        (self.wrecks.list, self.wrecks.dents) = (k.wrecks.clone(), k.dents.clone());
        self.pairs.now = k.pairs.clone();
        self.cloths.list = k.cloths.clone();
        self.fires.list = k.fires.clone();
        if let (Some(g), Some(k)) = (&mut self.garage, &k.garage) {
            g.go_back(k, &mut self.audio);
        }
        if let (Some(s), Some(k)) = (&mut self.scape, &k.rooted) {
            s.go_back(k);
        }
        self.dug_again(&k.dug);
        self.pools.go_back(&k.water);
        (self.scene.env, self.scene.sky, self.scene.fire) = k.scene.clone();
        if let (Some(p), Some(k)) = (&mut self.flat, &k.flat) {
            p.go_back(k);
        }
        if let Some(r) = &mut self.reel {
            let at = r.clock(k.plain.time);
            r.go_back(at, k.reel.as_ref());
        }
        self.events.clear();
        self.others.births.iter_mut().for_each(Vec::clear);
        (self.goto, self.prepare) = (None, None);
    }
}
