use super::{
    Remember,
    flat::{LINKS, MAPS},
    line::{JOINTS, Line},
    room::{Space, VOLUMES},
    shot::Noted,
    thing::{Thing, hold},
    tune::Tunes,
};
use crate::{
    scene::EntityDesc,
    world::{Entity, World},
};
use anyhow::Result;
use glam::{Quat, Vec3};
use serde_json::{Map, Value, json};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    sync::Arc,
};

#[derive(Default)]
pub struct Memory {
    pub(crate) base: BTreeMap<String, Vec<(u32, String, Thing)>>,
    pub(crate) lines: BTreeMap<String, Vec<Line>>,
    pub(crate) spaces: BTreeMap<String, Vec<Space>>,
    pub restored: Option<Value>,
    pub remember: Remember,
    pub(crate) tunes: Tunes,
    pub fresh: bool,
    scene: Value,
    pub(super) touched: BTreeSet<String>,
    pub(super) told: bool,
}
impl Memory {
    pub fn new(remember: Remember) -> Self {
        Self { remember, ..Default::default() }
    }
}
impl World {
    pub(crate) fn watch(&mut self, place: &str, mut born: Vec<(u32, String)>) {
        born.extend(self.line_things(place));
        for (id, _) in &born {
            if self.get(*id).is_some_and(|e| e.saved.is_some()) {
                self.get_mut(*id).unwrap().saved = None;
            }
        }
        let of = |(id, key): (u32, String)| self.get(id).map(|e| (id, key, Thing::of(e)));
        let list: Vec<_> = born.into_iter().filter_map(of).collect();
        self.memory.base.insert(place.into(), list);
        if place == self.scene_name {
            self.memory.scene = self.setting();
        }
    }
    pub(super) fn made(&self) -> impl Iterator<Item = (String, &Entity, &Arc<(EntityDesc, Thing)>)> {
        let all = self.entities.iter().filter_map(|e| Some((e, e.saved.as_ref()?)));
        all.enumerate().map(|(n, (e, s))| (format!("+{}", n + 1), e, s))
    }
    pub(super) fn note(&self, place: &str) -> Noted {
        let Some(base) = self.memory.base.get(place) else { return Noted::default() };
        let own = place == self.scene_name;
        let made: Vec<_> = if own { self.made().collect() } else { vec![] };
        let mut keys: HashMap<u32, &str> = base.iter().map(|(id, k, _)| (*id, &k[..])).collect();
        keys.extend(made.iter().map(|(k, e, _)| (e.id, &k[..])));
        let on = |e: &Entity, m: &mut Map<String, Value>| {
            if let Some(on) = e.char.as_ref().and_then(|c| c.mount).filter(|m| m.chair.is_none() && m.rate > 0.0)
                && let Some(by) = keys.get(&on.on).copied().or_else(|| Some(&self.base(on.on)?.1.1[..]))
            {
                m.insert("rides".into(), json!(by));
            }
            if let Some(l) = self.hung(e.id)
                && let Some(on) = l.parent
                && let Some(by) = keys.get(&on).copied().or_else(|| Some(&self.base(on)?.1.1[..]))
            {
                m.retain(|k, _| k != "pos" && k != "rot");
                m.insert("held".into(), hold(&l, by));
            }
        };
        let Noted { mut out, made: mut new } = Noted::default();
        for (id, k, was) in base {
            let Some(e) = self.get(*id) else {
                out.insert(k.clone(), json!({"gone": true}));
                continue;
            };
            let mut m = Thing::of(e).since(was);
            on(e, &mut m);
            self.note_broken(*id, &mut m);
            self.note_burnt(*id, &mut m);
            self.note_effect(*id, &mut m);
            self.note_car(*id, &mut m);
            self.note_moor(*id, &mut m);
            if !m.is_empty() {
                out.insert(k.clone(), Value::Object(m));
            }
        }
        for (k, e, s) in &made {
            let mut m = Thing::of(e).since(&s.1);
            on(e, &mut m);
            self.note_broken(e.id, &mut m);
            self.note_burnt(e.id, &mut m);
            self.note_effect(e.id, &mut m);
            self.note_car(e.id, &mut m);
            self.note_moor(e.id, &mut m);
            new.push((k.clone(), m, (*s).clone()));
        }
        out.extend(self.note_lines(place).map(|l| (JOINTS.into(), l)));
        out.extend(self.note_volumes(place).map(|v| (VOLUMES.into(), v)));
        if own {
            out.extend(self.note_maps().map(|m| (MAPS.into(), m)));
            out.extend(self.note_links().map(|l| (LINKS.into(), l)));
        }
        Noted { out, made: new }
    }
    fn write_down(&mut self, place: &str) {
        for (what, m) in [("_world", self.note(place).done()), ("_doors", self.doors_of(place))] {
            if m.is_empty() {
                self.strike_out(what, place);
            } else if let Some(all) = self.store.entry(what).or_insert_with(|| json!({})).as_object_mut() {
                all.insert(place.into(), Value::Object(m));
            }
        }
        self.memory.touched.insert(place.into());
        self.store_dirty = true;
    }
    fn forget(&mut self, place: &str) {
        self.memory.touched.insert(place.into());
        ["_world", "_doors"].into_iter().for_each(|what| self.strike_out(what, place));
    }
    fn strike_out(&mut self, what: &str, place: &str) {
        if let Some(all) = self.store.get_mut(what).and_then(Value::as_object_mut) {
            all.remove(place);
        }
    }
    pub(super) fn base(&self, id: u32) -> Option<(&str, &(u32, String, Thing))> {
        self.memory.base.iter().find_map(|(p, l)| Some((&p[..], l.iter().find(|b| b.0 == id)?)))
    }
    pub(crate) fn place_of(&self, id: u32) -> Option<&str> {
        self.base(id).map(|b| b.0)
    }
    pub(crate) fn keeps_scene(&self) -> bool {
        !self.memory.fresh
            && !self.others.follows()
            && self.scene.remember.unwrap_or(self.memory.remember == Remember::All)
    }
    pub(crate) fn keeps_zones(&self) -> bool {
        !self.memory.fresh && !self.others.follows() && self.memory.remember != Remember::None
    }
    pub(crate) fn missing(&self) -> Vec<u32> {
        let all = self.memory.base.values().flatten().map(|b| b.0);
        all.filter(|id| self.get(*id).is_none()).collect()
    }
    pub(crate) fn began(&self, id: u32) -> Option<(Vec3, Quat)> {
        self.base(id).map(|b| b.1.2.stand())
    }
    pub(crate) fn key_of(&self, id: u32) -> Option<String> {
        let named = || self.get(id).filter(|e| !e.name.is_empty()).map(|e| e.name.clone());
        self.base(id).map(|b| b.1.1.clone()).or_else(named)
    }
    pub(super) fn here_now(&self) -> Value {
        self.here(&self.memory.scene)
    }
    pub fn capture(&mut self) {
        let places: Vec<String> = self.memory.base.keys().cloned().collect();
        places.iter().for_each(|p| self.write_down(p));
        let here = self.here_now();
        self.store.insert("_here".into(), here);
        self.keep_sim();
        self.keep_ground();
        self.store_dirty = true;
    }
    pub fn kept(&mut self, all: bool) -> Map<String, Value> {
        if all {
            self.capture();
        } else {
            self.keep_ground();
        }
        let s = self.store.clone();
        self.forget_ground();
        if all {
            self.store.remove("_here");
            self.forget_sim();
        }
        s
    }
    pub(crate) fn leave(&mut self) {
        self.store.remove("_here");
        if self.memory.fresh {
            return self.forget_past();
        }
        if self.others.follows() {
            return;
        }
        let here = self.scene_name.clone();
        if self.keeps_scene() {
            self.write_down(&here);
            self.keep_sim();
            self.keep_ground();
        } else {
            self.forget_plants();
            self.forget_ground();
            self.forget(&here);
            self.forget_sim();
        }
        let zones: Vec<String> = self.memory.base.keys().filter(|p| **p != here).cloned().collect();
        zones.iter().for_each(|z| self.leave_zone(z));
    }
    pub(crate) fn leave_zone(&mut self, zone: &str) {
        if self.keeps_zones() {
            self.write_down(zone);
        } else if !self.others.follows() {
            self.forget(zone);
        }
        self.memory.base.remove(zone);
        self.memory.lines.remove(zone);
        self.memory.spaces.remove(zone);
    }
    pub(crate) fn restore(&mut self) -> Result<()> {
        if self.others.follows() {
            return Ok(());
        }
        self.recall_plants();
        self.recall_ground()?;
        let places: Vec<String> = self.memory.base.keys().cloned().collect();
        for p in &places {
            self.restore_place(p);
        }
        self.restore_sim();
        self.recall_doors();
        self.settle_nav();
        let Some(h) = self.store.remove("_here") else { return Ok(()) };
        if h.get("scene").and_then(Value::as_str) != Some(&self.scene_name) {
            return Ok(());
        }
        self.put_here(&h);
        self.memory.restored = Some(h);
        Ok(())
    }
    pub(crate) fn remember_spawned(&mut self, id: u32, d: &EntityDesc) {
        if d.save
            && let Some(e) = self.get_mut(id)
        {
            let d = EntityDesc { ground: false, pos: e.pos, ..d.clone() };
            e.saved = Some(Arc::new((d, Thing::of(e))));
        }
    }
}
