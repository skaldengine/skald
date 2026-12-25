//! `[[sound.emitter]]`: Quellen der Szene. Ein Gitter findet die in Hörweite, alle anderen kosten nichts, auch wenn
//! es Tausende sind.
use super::{
    Audio,
    item::{Owner, Place},
    shape::Shape,
};
use crate::{
    scene::EmitterDesc,
    world::{Ring, World},
};
use glam::Vec3;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    sync::Arc,
};

/// Kanten der Gitter: jede Quelle steht in dem, dessen Zellen mindestens so groß sind wie ihre Hörweite
const CELLS: [f32; 4] = [20.0, 80.0, 320.0, 1280.0];
/// So oft wird nachgesehen, wer in Hörweite ist (s)
const LOOK: f32 = 0.2;
/// So oft höchstens werden die Dinge neu durchgesehen, an denen Quellen hängen (s)
const RENEW: f32 = 0.5;
const OWN: u32 = u32::MAX;

struct Spot {
    pos: Vec3,
    reach: f32,
    emitter: u32,
    entity: u32,
}
struct Emitter {
    d: EmitterDesc,
    reach: f32,
    /// Linie oder Quader, in zwei Hälften
    shape: Option<Arc<Shape>>,
}
#[derive(Default)]
pub(super) struct Field {
    all: Vec<Emitter>,
    own: HashMap<u32, Emitter>,
    spots: Vec<Spot>,
    grid: [HashMap<(i32, i32), Vec<u32>>; 4],
    /// Reicht weiter als die größten Zellen, etwa ein langer Fluss: Nach ihr wird immer gesehen
    wide: Vec<u32>,
    /// Hängt an einem Ding: Wo es gerade ist, weiß nur die Welt, auch ein Aufzug oder ein Zug fährt irgendwann los
    moving: Vec<u32>,
    /// Was gerade klingt, bei einzelnen Klängen mit der Zeit bis zum nächsten
    live: BTreeMap<(u32, u32), f32>,
    key: (u64, usize, u32),
    looked: f32,
    renewed: f32,
    from: Vec3,
}
impl Field {
    pub fn clear(&mut self) {
        *self = Self::default();
    }
    pub fn count(&self) -> (usize, usize) {
        (self.spots.len(), self.live.len())
    }
    fn renew(&mut self, w: &World, reach: impl Fn(&EmitterDesc) -> f32) {
        self.all = w
            .places()
            .flat_map(|s| &s.sound.emitter)
            .map(|d| {
                let cube = d.cube != Vec3::ZERO && d.on.is_empty();
                let shape = if d.path.len() > 1 {
                    Some(Arc::new(Shape::path(&d.path.iter().map(|p| *p + d.pos).collect::<Vec<_>>())))
                } else {
                    cube.then(|| Arc::new(Shape::cube(d.pos, d.cube, d.yaw)))
                };
                Emitter { reach: reach(d), shape, d: d.clone() }
            })
            .collect();
        self.spots.clear();
        self.moving.clear();
        self.wide.clear();
        self.grid.iter_mut().for_each(HashMap::clear);
        for (k, e) in self.all.iter().enumerate() {
            let emitter = k as u32;
            if e.d.on.is_empty() {
                // Lange Quellen zählen ab ihrem nächsten Punkt, das Gitter bekommt ihren Umkreis dazu
                let (pos, more) = e.shape.as_ref().map_or((e.d.pos, 0.0), |s| s.ball());
                self.spots.push(Spot { pos, reach: e.reach + more, emitter, entity: 0 });
                continue;
            }
            let on = &e.d.on;
            for x in w.entities.iter().filter(|x| x.name == *on || x.model == *on || x.tags.contains(on)) {
                self.moving.push(self.spots.len() as u32);
                self.spots.push(Spot { pos: x.pos + e.d.pos, reach: e.reach, emitter, entity: x.id });
            }
        }
        self.own.clear();
        for x in w.entities.iter() {
            let Some(d) = &x.sound else { continue };
            let reach = reach(d);
            self.own.insert(x.id, Emitter { d: (**d).clone(), reach, shape: None });
            self.moving.push(self.spots.len() as u32);
            self.spots.push(Spot { pos: x.pos + d.pos, reach, emitter: OWN, entity: x.id });
        }
        self.sort();
    }
    /// Jede mit festem Ort in ihr Gitter
    fn sort(&mut self) {
        for (k, s) in self.spots.iter().enumerate().filter(|s| s.1.entity == 0) {
            let Some(g) = CELLS.iter().position(|c| *c >= s.reach) else {
                self.wide.push(k as u32);
                continue;
            };
            self.grid[g].entry(cell(s.pos, CELLS[g])).or_default().push(k as u32);
        }
    }
    /// Quellen in Hörweite
    fn near(&self, ear: Vec3, w: &World) -> Vec<u32> {
        let heard = |k: &&u32| {
            let s = &self.spots[**k as usize];
            s.pos.distance_squared(ear) < s.reach * s.reach
        };
        let mut v: Vec<u32> = self.wide.iter().filter(heard).copied().collect();
        for (g, size) in self.grid.iter().zip(CELLS).filter(|g| !g.0.is_empty()) {
            let (x, z) = cell(ear, size);
            for c in (-1..=1).flat_map(|i| (-1..=1).map(move |k| (x + i, z + k))) {
                v.extend(g.get(&c).into_iter().flatten().filter(heard));
            }
        }
        for k in &self.moving {
            let s = &self.spots[*k as usize];
            let Some(off) = of(&self.all, &self.own, (s.emitter, s.entity)).map(|e| e.d.pos) else { continue };
            let is_near = w.get(s.entity).is_some_and(|e| (e.pos + off).distance(ear) < s.reach);
            if is_near && w.tree.is_active(s.entity) {
                v.push(*k);
            }
        }
        v.sort_unstable();
        v.dedup();
        v
    }
}
fn of<'a>(all: &'a [Emitter], own: &'a HashMap<u32, Emitter>, k: (u32, u32)) -> Option<&'a Emitter> {
    if k.0 == OWN { own.get(&k.1) } else { all.get(k.0 as usize) }
}
fn cell(p: Vec3, size: f32) -> (i32, i32) {
    ((p.x / size).floor() as i32, (p.z / size).floor() as i32)
}
impl Audio {
    /// So weit ist ein Klang mit diesen Angaben zu hören
    fn reach(&self, name: &str, range: Option<f32>, size: Option<f32>) -> f32 {
        let r = self.book.sound.get(name);
        let size = size.or(r.and_then(|r| r.size));
        range.or(r.and_then(|r| r.range)).unwrap_or(size.map_or(20.0, |s| (s * 60.0).clamp(20.0, 600.0)))
    }
    pub(super) fn run_emitters(&mut self, w: &World) {
        let last = w.entities.last().map_or(0, |e| e.id);
        let key = (w.zone_key(), w.entities.len(), last);
        let mut f = std::mem::take(&mut self.emit);
        let fresh = f.key == Default::default();
        if fresh || (key != f.key && self.clock - f.renewed > RENEW) {
            let sounds = !f.own.is_empty() || w.entities.iter().any(|e| e.sound.is_some());
            if fresh || sounds || key.0 != f.key.0 || f.all.iter().any(|e| !e.d.on.is_empty()) {
                f.renew(w, |d| self.reach(&d.sound, d.range, d.size));
            }
            // Kommt oder geht eine Zone, haben die Quellen andere Nummern. Wer noch da ist, nennt sich gleich wieder
            if key.0 != f.key.0 && !fresh {
                f.live.clear();
                self.let_go(|o| matches!(o, Owner::Spot(..)));
            }
            (f.key, f.renewed, f.looked) = (key, self.clock, f32::MIN);
        }
        if !f.spots.is_empty() || !f.live.is_empty() {
            self.look(&mut f, w);
        }
        self.emit = f;
    }
    fn look(&mut self, f: &mut Field, w: &World) {
        let due = self.clock - f.looked > LOOK || f.from.distance(self.ear.pos) > 2.0;
        if due {
            let mut near = f.near(self.ear.pos, w);
            near.extend(w.other_ears().flat_map(|o| f.near(o.0, w)));
            let ids: BTreeSet<(u32, u32)> =
                near.iter().map(|k| &f.spots[*k as usize]).map(|s| (s.emitter, s.entity)).collect();
            // Wer außer Hörweite ist oder verschwunden, geht
            let gone: Vec<_> = f.live.keys().filter(|k| !ids.contains(k)).copied().collect();
            for k in gone {
                f.live.remove(&k);
                (-1..=1).for_each(|h| self.stop(&Owner::Spot(k.0, k.1, h), 0.4));
            }
            for k in ids {
                self.emit_one(f, k, w);
            }
            (f.looked, f.from) = (self.clock, self.ear.pos);
        }
        // Einzelne Klänge in zufälligen Abständen
        let ready: Vec<_> = f.live.iter().filter(|(_, t)| **t < self.clock).map(|(k, _)| *k).collect();
        for k in ready {
            let Some(e) = of(&f.all, &f.own, k) else { continue };
            let Some([a, b]) = e.d.every else { continue };
            f.live.insert(k, self.clock + self.rng.range(a, b.max(a)).max(0.05));
            if self.values.hold_for_any(&e.d.when) {
                let how = ring(&e.d, k.1);
                self.play(&e.d.sound, &how, w);
            }
        }
    }
    fn emit_one(&mut self, f: &mut Field, k: (u32, u32), w: &World) {
        let Some(e) = of(&f.all, &f.own, k) else { return };
        if let Some([_, b]) = e.d.every {
            let first = self.clock + self.rng.f() * b;
            f.live.entry(k).or_insert(first);
            return;
        }
        let on = self.values.hold_for_any(&e.d.when);
        if !on && !f.live.contains_key(&k) {
            return;
        }
        f.live.insert(k, f32::INFINITY);
        let (vol, how) = (if on { 1.0 } else { 0.0 }, ring(&e.d, k.1));
        match &e.shape {
            None => self.keep(Owner::Spot(k.0, k.1, 0), &e.d.sound, vol, e.d.fade, &how, w),
            Some(s) => {
                // Zwei Hälften mit verschiedenem Anfang: So klingt eine lange Quelle breit
                for half in [-1, 1] {
                    let owner = Owner::Spot(k.0, k.1, half);
                    self.keep(owner.clone(), &e.d.sound, vol, e.d.fade, &how, w);
                    let start = 1.0 + self.rng.f() * 60.0;
                    if let Some(i) = self.items.iter_mut().find(|i| i.owner == owner && !i.leaving) {
                        if half == 1 && i.clock == 0.0 && i.voice.is_none() {
                            i.clock = start;
                        }
                        i.size = i.size.or(Some(2.0));
                        i.place = Place::Along(s.clone(), half);
                    }
                }
            }
        }
    }
}
fn ring(d: &EmitterDesc, entity: u32) -> Ring {
    Ring {
        pos: Some(d.pos),
        on: (entity != 0).then_some(entity),
        vol: Some(d.vol),
        pitch: Some(d.pitch),
        range: d.range,
        size: d.size,
        values: d.values,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{assets::Assets, scene::SceneDesc};
    #[test]
    fn a_long_river_is_heard_from_everywhere_along_it() {
        let w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 1).unwrap();
        let spot = |x: f32, reach| Spot { pos: Vec3::X * x, reach, emitter: 0, entity: 0 };
        let mut f =
            Field { spots: vec![spot(4000.0, 4100.0), spot(9000.0, 4100.0), spot(30.0, 40.0)], ..Default::default() };
        f.sort();
        assert_eq!(f.near(Vec3::ZERO, &w), [0, 2]);
    }
    #[test]
    fn a_train_is_heard_where_it_is_now() {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 1).unwrap();
        let id = w.add("train", "");
        w.scene.sound.emitter.push(toml::from_str("sound = \"synth:wind\"\non = \"train\"\n").unwrap());
        let mut f = Field::default();
        f.renew(&w, |_| 20.0);
        assert_eq!(f.near(Vec3::ZERO, &w), [0]);
        w.get_mut(id).unwrap().pos = Vec3::X * 500.0;
        assert!(f.near(Vec3::ZERO, &w).is_empty());
        assert_eq!(f.near(Vec3::X * 495.0, &w), [0]);
    }
    #[test]
    fn a_sound_is_heard_where_its_object_is_until_it_is_switched_off() {
        let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 1).unwrap();
        let sound = EmitterDesc { sound: "synth:wind".into(), ..Default::default() };
        let d = crate::scene::EntityDesc { pos: Vec3::X * 500.0, sound: Some(Box::new(sound)), ..Default::default() };
        let id = w.spawn(&d).unwrap();
        let mut f = Field::default();
        f.renew(&w, |_| 20.0);
        assert!(f.near(Vec3::ZERO, &w).is_empty());
        assert_eq!(f.near(Vec3::X * 495.0, &w), [0]);
        w.tree.switch(id, false);
        assert!(f.near(Vec3::X * 495.0, &w).is_empty());
    }
}
