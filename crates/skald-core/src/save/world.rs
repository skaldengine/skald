//! Was in der Welt anders ist als am Anfang: aufschreiben und nach dem Laden wiederherstellen.
//! Im Spielstand steht es unter `_world.<szene oder zone>`, je Ding ein Eintrag mit den geänderten Werten, und unter
//! `_doors.<szene oder zone>` je Tür.
use super::{
    Remember,
    here::MAPS,
    thing::{Thing, held, hold, put_on},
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
    base: BTreeMap<String, Vec<(u32, String, Thing)>>,
    /// Geladener Spielstand: die Kamera und was sonst nur für diesen Augenblick galt
    pub restored: Option<Value>,
    pub remember: Remember,
    /// Stimmung, Himmel, Feuer und Wetter, wie die Szenendatei sie nennt
    scene: Value,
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
    /// Nach dem Aufbau: Dinge, die in einer Szenendatei stehen, von jetzt an im Auge behalten
    pub(crate) fn watch(&mut self, place: &str, born: Vec<(u32, String)>) {
        let of = |(id, key): (u32, String)| self.get(id).map(|e| (id, key, Thing::of(e)));
        let list: Vec<_> = born.into_iter().filter_map(of).collect();
        self.memory.base.insert(place.into(), list);
        if place == self.scene_name {
            self.memory.scene = self.setting();
        }
    }
    /// Unterschiede einer Szene oder Zone aufschreiben
    fn note(&self, place: &str) -> Map<String, Value> {
        let Some(base) = self.memory.base.get(place) else { return Map::new() };
        let keys: HashMap<u32, &str> = base.iter().map(|(id, k, _)| (*id, &k[..])).collect();
        // Am Träger zählt nur die Lage zu ihm
        let on = |e: &Entity, m: &mut Map<String, Value>| {
            if let Some(a) = &e.attach
                && let Some(by) = keys.get(&a.parent)
            {
                m.retain(|k, _| k != "pos" && k != "rot");
                m.insert("held".into(), hold(a, by));
            }
        };
        let mut out = Map::new();
        for (id, k, was) in base {
            let Some(e) = self.get(*id) else {
                out.insert(k.clone(), json!({"gone": true}));
                continue;
            };
            let mut m = Thing::of(e).since(was);
            on(e, &mut m);
            self.note_broken(*id, &mut m);
            if !m.is_empty() {
                out.insert(k.clone(), Value::Object(m));
            }
        }
        if place == self.scene_name {
            let mut n = 0;
            for e in self.entities.iter() {
                let Some(s) = &e.saved else { continue };
                let mut m = Thing::of(e).since(&s.1);
                on(e, &mut m);
                self.note_broken(e.id, &mut m);
                m.insert("new".into(), serde_json::to_value(&s.0).unwrap_or_default());
                n += 1;
                out.insert(format!("+{n}"), Value::Object(m));
            }
            out.extend(self.note_maps().map(|m| (MAPS.into(), m)));
        }
        out
    }
    fn write_down(&mut self, place: &str) {
        for (what, m) in [("_world", self.note(place)), ("_doors", self.doors_of(place))] {
            if m.is_empty() {
                self.strike_out(what, place);
            } else if let Some(all) = self.store.entry(what).or_insert_with(|| json!({})).as_object_mut() {
                all.insert(place.into(), Value::Object(m));
            }
        }
        self.store_dirty = true;
    }
    fn forget(&mut self, place: &str) {
        ["_world", "_doors"].into_iter().for_each(|what| self.strike_out(what, place));
    }
    fn strike_out(&mut self, what: &str, place: &str) {
        if let Some(all) = self.store.get_mut(what).and_then(Value::as_object_mut) {
            all.remove(place);
        }
    }
    fn base(&self, id: u32) -> Option<(&str, &(u32, String, Thing))> {
        self.memory.base.iter().find_map(|(p, l)| Some((&p[..], l.iter().find(|b| b.0 == id)?)))
    }
    /// Szene oder Zone, in deren Datei dieses Ding steht
    pub(crate) fn place_of(&self, id: u32) -> Option<&str> {
        self.base(id).map(|b| b.0)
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
    /// Alles aufschreiben, um genau hier weiterzuspielen
    pub fn capture(&mut self) {
        let places: Vec<String> = self.memory.base.keys().cloned().collect();
        places.iter().for_each(|p| self.write_down(p));
        let here = self.here(&self.memory.scene);
        self.store.insert("_here".into(), here);
        self.keep_sim();
        self.store_dirty = true;
    }
    /// Spielstand dieses Augenblicks, wie ihn eine Datei hätte. `all`: auch, was in der Szene geschah
    pub fn kept(&mut self, all: bool) -> Map<String, Value> {
        if !all {
            return self.store.clone();
        }
        self.capture();
        let s = self.store.clone();
        self.store.remove("_here");
        self.forget_sim();
        s
    }
    /// Die Szene wird verlassen: behalten oder vergessen, was in ihr geschah
    pub(crate) fn leave(&mut self) {
        self.store.remove("_here");
        let here = self.scene_name.clone();
        if self.scene.remember.unwrap_or(self.memory.remember == Remember::All) {
            self.write_down(&here);
            self.keep_sim();
        } else {
            self.forget_plants();
            self.forget(&here);
            self.forget_sim();
        }
        let zones: Vec<String> = self.memory.base.keys().filter(|p| **p != here).cloned().collect();
        zones.iter().for_each(|z| self.leave_zone(z));
    }
    /// Ein neues Spiel beginnt gleich: nichts von dem, was in irgendeiner Szene oder Zone geschah, gilt noch
    pub(crate) fn forget_all(&mut self) {
        // Beim Verlassen käme es sonst wieder dazu
        self.scene.remember = Some(false);
        self.memory.remember = Remember::None;
        for what in ["_world", "_doors", "_felled", "_sim", "_here"] {
            self.store.remove(what);
        }
        self.store_dirty = true;
    }
    pub(crate) fn leave_zone(&mut self, zone: &str) {
        if self.memory.remember == Remember::None {
            self.forget(zone);
        } else {
            self.write_down(zone);
        }
        self.memory.base.remove(zone);
    }
    /// Vor dem Skript: Welt so herrichten, wie der Spielstand sie beschreibt
    pub(crate) fn restore(&mut self) -> Result<()> {
        self.recall_plants();
        let places: Vec<String> = self.memory.base.keys().cloned().collect();
        for p in &places {
            self.restore_place(p)?;
        }
        self.restore_sim()?;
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
    pub(crate) fn restore_place(&mut self, place: &str) -> Result<()> {
        let saved = self.store.get("_world").and_then(|w| w.get(place)).and_then(Value::as_object).cloned();
        let Some(saved) = saved else { return Ok(()) };
        let ids: HashMap<String, u32> =
            self.memory.base.get(place).into_iter().flatten().map(|(id, k, _)| (k.clone(), *id)).collect();
        if let Some(m) = saved.get(MAPS) {
            self.put_maps(m);
        }
        for (k, v) in saved.iter().filter(|s| s.0 != MAPS) {
            let Some(m) = v.as_object() else { continue };
            let id = match (ids.get(k), m.get("new")) {
                (Some(id), _) => *id,
                (None, Some(d)) => match self.revive(d) {
                    Some(id) => id,
                    None => continue,
                },
                // Steht nicht mehr in der Szene, das Spiel ist neuer als der Spielstand
                (None, None) => continue,
            };
            if m.contains_key("gone") {
                self.remove(id);
            } else {
                self.put_back(id, m, &ids)?;
            }
        }
        self.move_pegs();
        Ok(())
    }
    fn revive(&mut self, d: &Value) -> Option<u32> {
        let d: EntityDesc = serde_json::from_value(d.clone()).ok()?;
        self.spawn(&d).inspect_err(|e| log::warn!("a saved entity cannot be placed: {e:#}")).ok()
    }
    fn put_back(&mut self, id: u32, m: &Map<String, Value>, ids: &HashMap<String, u32>) -> Result<()> {
        if let Some(n) = m.get("model").and_then(Value::as_str)
            && let Err(e) = self.set_model(id, n)
        {
            log::warn!("save: {e:#}");
        }
        if let Some(s) = m.get("sprite").and_then(|s| serde_json::from_value(s.clone()).ok())
            && let Err(e) = self.redraw(id, s)
        {
            log::warn!("save: {e:#}");
        }
        let Some(e) = self.get_mut(id) else { return Ok(()) };
        let on = e.body.as_ref().is_some_and(|b| b.on);
        let (loose, boat) = (e.body.as_ref().is_some_and(|b| b.mass > 0.0), e.boat.is_some());
        let resized = m.contains_key("scale");
        put_on(e, m);
        if let Some(h) = m.get("held") {
            e.attach = held(h, |k| ids.get(k).copied());
        }
        if e.body2.is_some() {
            let on = m.get("solid").and_then(Value::as_bool).unwrap_or(true);
            self.body_on(id, on);
            return Ok(());
        }
        let want = m.get("solid").and_then(Value::as_bool).unwrap_or(on);
        if on && (!want || loose && resized) {
            self.collider(id, false)?;
        }
        // Sonst zieht derselbe Körper um: An ihm hängen Gelenke, Räder und der Rumpf eines Boots
        if let Some(i) = self.index(id).filter(|_| loose || boat) {
            self.settle_body(i);
        }
        if want {
            self.collider(id, true)?;
        }
        self.break_again(id, m);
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
