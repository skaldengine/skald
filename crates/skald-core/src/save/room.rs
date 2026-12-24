//! Räume (`[[volume]]`) im Spielstand: was ein Skript an ihnen geändert oder welche es entfernt hat.
use super::here::patch;
use crate::world::World;
use serde_json::{Map, Value, json};

/// Hier stehen sie zwischen den Dingen einer Szene
pub(super) const VOLUMES: &str = "[[volume]]";

/// Nummer, Schlüssel und Beschreibung, wie die Szene sie nennt
pub struct Space {
    id: u32,
    key: String,
    first: Value,
}
impl World {
    /// Eben angelegt, als `n`. in seiner Datei
    pub(crate) fn know_volume(&mut self, place: &str, n: usize, id: u32) {
        let Some(v) = self.yard.volumes.iter().find(|v| v.id == id) else { return };
        let all = self.memory.spaces.entry(place.into()).or_default();
        let free = !v.desc.name.is_empty() && all.iter().all(|s| s.key != v.desc.name);
        let key = if free { v.desc.name.clone() } else { format!("no. {}", n + 1) };
        all.push(Space { id, key, first: json!(v.desc) });
    }
    pub(super) fn note_volumes(&self, place: &str) -> Option<Value> {
        let mut all = Map::new();
        for s in self.memory.spaces.get(place)? {
            let now = self.yard.volumes.iter().find(|v| v.id == s.id).map(|v| json!(v.desc));
            match now {
                None => all.insert(s.key.clone(), json!({"gone": true})),
                Some(Value::Object(mut m)) => {
                    m.retain(|k, v| s.first.get(k) != Some(v));
                    if m.is_empty() {
                        continue;
                    }
                    all.insert(s.key.clone(), Value::Object(m))
                }
                Some(_) => continue,
            };
        }
        (!all.is_empty()).then_some(Value::Object(all))
    }
    pub(super) fn put_volumes(&mut self, place: &str, saved: &Value) {
        for s in self.memory.spaces.get(place).into_iter().flatten() {
            let Some(new) = saved.get(&s.key) else { continue };
            if new.get("gone").is_some() {
                self.yard.volumes.retain(|v| v.id != s.id);
            } else if let Some(v) = self.yard.volumes.iter_mut().find(|v| v.id == s.id) {
                patch(&mut v.desc, Some(new), "volume");
            }
        }
    }
}
