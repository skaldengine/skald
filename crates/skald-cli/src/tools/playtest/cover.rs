//! Was schon gesehen wurde: Orte, benutzte Handlungen, Gespräche, Aufgaben, Szenen.
use glam::Vec3;
use serde::{Deserialize, Serialize};
use skald_core::{
    input::{Actions, Bits},
    world::World,
};
use std::collections::{BTreeMap, BTreeSet};

/// Kante eines Felds der Karte in Metern
pub const FIELD: f32 = 2.0;
type Spot = (i32, i32);
pub type Places = BTreeMap<String, BTreeMap<Spot, u32>>;

#[derive(Clone, Debug, Default)]
pub struct Cover {
    /// Szene → Feld → Zehntelsekunden
    pub places: Places,
    pub actions: BTreeSet<String>,
    /// `file/node`, `quest.step=done`, Tatsachen
    pub story: BTreeSet<String>,
    /// Orte aus früheren Läufen
    past: BTreeMap<String, BTreeSet<Spot>>,
    down: Bits,
}
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Sum {
    pub places: BTreeMap<String, Vec<[i32; 3]>>,
    pub actions: BTreeSet<String>,
    pub story: BTreeSet<String>,
}
fn spot(p: Vec3) -> Spot {
    ((p.x / FIELD).floor() as i32, (p.z / FIELD).floor() as i32)
}
impl Cover {
    /// Ein neuer Lauf, der weiß, wo die bisherigen waren
    pub fn after(s: &Cover) -> Self {
        let past = s.places.iter().map(|(n, p)| (n.clone(), p.keys().copied().collect())).collect();
        Self { past, ..Default::default() }
    }
    pub fn seen(&self, scene: &str, p: Vec3) -> bool {
        self.places.get(scene).is_some_and(|m| m.contains_key(&spot(p)))
    }
    pub fn before(&self, scene: &str, p: Vec3) -> bool {
        self.past.get(scene).is_some_and(|m| m.contains(&spot(p)))
    }
    /// Alle Zehntelsekunde
    pub fn note(&mut self, scene: &str, p: Vec3) {
        if !self.places.contains_key(scene) {
            self.places.insert(scene.into(), BTreeMap::new());
        }
        *self.places.get_mut(scene).unwrap().entry(spot(p)).or_default() += 1;
    }
    pub fn press(&mut self, down: Bits, acts: &Actions) {
        let new = down & !self.down;
        self.down |= down;
        if new != 0 {
            let on = acts.list.iter().enumerate().filter(|(k, _)| new >> k & 1 != 0);
            self.actions.extend(on.map(|(_, a)| a.name.clone()));
        }
    }
    /// Jede Sekunde: Stand der Aufgaben und Tatsachen
    pub fn tell(&mut self, w: &World) {
        if let Some(q) = w.store.get("quests").and_then(|q| q.as_object()) {
            for (id, q) in q {
                self.story.insert(format!("quest {id}={}", q["state"].as_str().unwrap_or("")));
                for (s, v) in q["steps"].as_object().into_iter().flatten() {
                    self.story.insert(format!("quest {id}.{s}={}", v.as_str().unwrap_or("")));
                }
            }
        }
        for (n, v) in w.store.get("facts").and_then(|f| f.as_object()).into_iter().flatten() {
            self.story.insert(format!("fact {n}={v}"));
        }
        // Besuchte Knoten und gewählte Antworten, wie `skald/dialogue` sie sich merkt
        for (kind, word) in [("seen", "talk"), ("picked", "answer")] {
            let all = w.store.get("_talks").and_then(|t| t[kind].as_object());
            all.into_iter().flatten().for_each(|(n, _)| drop(self.story.insert(format!("{word} {n}"))));
        }
    }
    pub fn add(&mut self, o: &Cover) {
        for (n, m) in &o.places {
            let own = self.places.entry(n.clone()).or_default();
            m.iter().for_each(|(k, v)| *own.entry(*k).or_default() += v);
        }
        self.actions.extend(o.actions.iter().cloned());
        self.story.extend(o.story.iter().cloned());
    }
    pub fn sum(&self) -> Sum {
        let list = |m: &BTreeMap<Spot, u32>| m.iter().map(|(k, v)| [k.0, k.1, *v as i32]).collect();
        let places = self.places.iter().map(|(n, m)| (n.clone(), list(m))).collect();
        Sum { places, actions: self.actions.clone(), story: self.story.clone() }
    }
}
