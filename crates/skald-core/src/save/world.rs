//! Was in der Welt anders ist als am Anfang: aufschreiben und nach dem Laden wiederherstellen.
//! Im Spielstand steht es unter `_world.<szene oder zone>`, je Ding ein Eintrag mit den geänderten Werten, und unter
//! `_doors.<szene oder zone>` je Tür.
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

/// Wie die Dinge einer Szene oder Zone am Anfang waren
#[derive(Default)]
pub struct Memory {
    /// Szene oder Zone → Dinge mit Nummer, Schlüssel und Anfang
    pub(crate) base: BTreeMap<String, Vec<(u32, String, Thing)>>,
    /// Szene oder Zone → ihre Gelenke, Seile und Wagen
    pub(crate) lines: BTreeMap<String, Vec<Line>>,
    pub(crate) spaces: BTreeMap<String, Vec<Space>>,
    /// Geladener Spielstand: die Kamera und was sonst nur für diesen Augenblick galt
    pub restored: Option<Value>,
    pub remember: Remember,
    /// Welche Musik läuft
    pub(crate) tunes: Tunes,
    /// Ein neues Spiel beginnt: Beim Verlassen der Szene bleibt nichts von ihr und den anderen
    pub fresh: bool,
    /// Stimmung, Himmel, Feuer und Wetter, wie die Szenendatei sie nennt
    scene: Value,
    /// Szenen und Zonen, deren Aufgeschriebenes sich geändert hat, seit jemand den Spielstand sah, und ob überhaupt
    pub(super) touched: BTreeSet<String>,
    pub(super) told: bool,
}
impl Memory {
    pub fn new(remember: Remember) -> Self {
        Self { remember, ..Default::default() }
    }
}
/// Name, sonst Modell und Ort: bleibt gleich, wenn in der Szene etwas dazukommt
pub fn key(d: &EntityDesc) -> String {
    if !d.name.is_empty() {
        return d.name.clone();
    }
    let what = d.character.as_ref().unwrap_or(&d.model);
    key_at(what, d.pos)
}
pub fn key_at(what: &str, p: Vec3) -> String {
    format!("{what}@{:.2},{:.2},{:.2}", p.x, p.y, p.z)
}
/// Dinge aus Prefabs ohne eigenen Namen heißen alle gleich. Dann gehört ihr Ort zum Schlüssel, und stehen sie auch noch
/// an derselben Stelle, eine Zahl
pub fn tell_apart(born: &mut [(u32, String)], at: impl Fn(u32) -> glam::Vec3) {
    let twice: Vec<bool> = {
        let mut n: HashMap<&str, u32> = HashMap::new();
        born.iter().for_each(|b| *n.entry(&b.1).or_default() += 1);
        born.iter().map(|b| n[&b.1[..]] > 1).collect()
    };
    let mut seen = BTreeSet::new();
    for ((id, key), _) in born.iter_mut().zip(twice).filter(|b| b.1) {
        let plain = key_at(key, at(*id));
        let mut n = 1;
        *key = plain.clone();
        while !seen.insert(key.clone()) {
            n += 1;
            *key = format!("{plain} {n}");
        }
    }
}
impl World {
    /// Nach dem Aufbau: Dinge, die in einer Szenendatei stehen, von jetzt an im Auge behalten, auch die Glieder ihrer
    /// Seile
    pub(crate) fn watch(&mut self, place: &str, mut born: Vec<(u32, String)>) {
        born.extend(self.line_things(place));
        // Auch wer hier `save = true` schreibt, steht in der Datei. Als Erzeugtes gäbe es ihn nach dem Laden zweimal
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
    /// Was ein Skript hinstellte und in den Spielstand soll. Es gehört zur Szene und heißt der Reihe nach
    pub(super) fn made(&self) -> impl Iterator<Item = (String, &Entity, &Arc<(EntityDesc, Thing)>)> {
        let all = self.entities.iter().filter_map(|e| Some((e, e.saved.as_ref()?)));
        all.enumerate().map(|(n, (e, s))| (format!("+{}", n + 1), e, s))
    }
    /// Unterschiede einer Szene oder Zone aufschreiben
    pub(super) fn note(&self, place: &str) -> Noted {
        let Some(base) = self.memory.base.get(place) else { return Noted::default() };
        let own = place == self.scene_name;
        let made: Vec<_> = if own { self.made().collect() } else { vec![] };
        let mut keys: HashMap<u32, &str> = base.iter().map(|(id, k, _)| (*id, &k[..])).collect();
        keys.extend(made.iter().map(|(k, e, _)| (e.id, &k[..])));
        // Am Träger zählt nur die Lage zu ihm. Er kann auch aus der Szene oder einer anderen Zone sein
        let on = |e: &Entity, m: &mut Map<String, Value>| {
            if let Some(on) = e.char.as_ref().and_then(|c| c.mount).filter(|m| m.chair.is_none() && m.rate > 0.0)
                && let Some(by) = keys.get(&on.on).copied().or_else(|| Some(&self.base(on.on)?.1.1[..]))
            {
                m.insert("rides".into(), json!(by));
            }
            if let Some(a) = &e.attach
                && let Some(by) = keys.get(&a.parent).copied().or_else(|| Some(&self.base(a.parent)?.1.1[..]))
            {
                m.retain(|k, _| k != "pos" && k != "rot");
                m.insert("held".into(), hold(a, by));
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
    /// Szene oder Zone, in deren Datei dieses Ding steht
    pub(crate) fn place_of(&self, id: u32) -> Option<&str> {
        self.base(id).map(|b| b.0)
    }
    /// Bleibt in dieser Szene, was geschah, wenn man sie verlässt?
    pub(crate) fn keeps_scene(&self) -> bool {
        !self.memory.fresh
            && !self.others.follows()
            && self.scene.remember.unwrap_or(self.memory.remember == Remember::All)
    }
    /// Und in ihren Zonen?
    pub(crate) fn keeps_zones(&self) -> bool {
        !self.memory.fresh && !self.others.follows() && self.memory.remember != Remember::None
    }
    /// Dinge aus den Dateien der Szene und ihrer Zonen, die es nicht mehr gibt
    pub(crate) fn missing(&self) -> Vec<u32> {
        let all = self.memory.base.values().flatten().map(|b| b.0);
        all.filter(|id| self.get(*id).is_none()).collect()
    }
    /// Lage, in der es dort steht
    pub(crate) fn began(&self, id: u32) -> Option<(Vec3, Quat)> {
        self.base(id).map(|b| b.1.2.stand())
    }
    /// Unter diesem Namen findet ein Spielstand es wieder
    pub(crate) fn key_of(&self, id: u32) -> Option<String> {
        let named = || self.get(id).filter(|e| !e.name.is_empty()).map(|e| e.name.clone());
        self.base(id).map(|b| b.1.1.clone()).or_else(named)
    }
    pub(super) fn here_now(&self) -> Value {
        self.here(&self.memory.scene)
    }
    /// Alles aufschreiben, um genau hier weiterzuspielen
    pub fn capture(&mut self) {
        let places: Vec<String> = self.memory.base.keys().cloned().collect();
        places.iter().for_each(|p| self.write_down(p));
        let here = self.here_now();
        self.store.insert("_here".into(), here);
        self.keep_sim();
        self.keep_ground();
        self.store_dirty = true;
    }
    /// Spielstand dieses Augenblicks, wie ihn eine Datei hätte. `all`: auch, was in der Szene geschah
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
    /// Die Szene wird verlassen: behalten oder vergessen, was in ihr geschah
    pub(crate) fn leave(&mut self) {
        self.store.remove("_here");
        if self.memory.fresh {
            return self.forget_past();
        }
        // Was in der Welt eines Servers geschah, gehört nicht in den eigenen Spielstand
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
    /// Vor dem Skript: Welt so herrichten, wie der Spielstand sie beschreibt
    pub(crate) fn restore(&mut self) -> Result<()> {
        // Was in der Welt eines Servers geschah, erzählt er. Der eigene Spielstand weiß nur von einer anderen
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
        // Was fehlt, umfiel oder woanders steht, ändert die Wege, noch bevor das Skript nach einem fragt
        self.settle_nav();
        let Some(h) = self.store.remove("_here") else { return Ok(()) };
        if h.get("scene").and_then(Value::as_str) != Some(&self.scene_name) {
            return Ok(());
        }
        self.put_here(&h);
        self.memory.restored = Some(h);
        Ok(())
    }
    /// Vom Skript erzeugt mit `save = true`: kommt mit der Beschreibung in den Spielstand
    pub(crate) fn remember_spawned(&mut self, id: u32, d: &EntityDesc) {
        if d.save
            && let Some(e) = self.get_mut(id)
        {
            let d = EntityDesc { ground: false, pos: e.pos, ..d.clone() };
            e.saved = Some(Arc::new((d, Thing::of(e))));
        }
    }
}
