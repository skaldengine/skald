//! Was ein Skript an einer 2D-Szene selbst ändert: Leinwand, Ebenen und Luft, Kacheln und gelöste Gelenke.
use super::here::patch;
use crate::{
    flat::{Placed, Plane},
    world::World,
};
use serde_json::{Map, Value, json};

/// Hier stehen die Kacheln zwischen den Dingen einer Szene, und hier ihre gelösten `[[link]]`
pub(super) const MAPS: &str = "[[map]]";
pub(super) const LINKS: &str = "[[link]]";

impl World {
    /// Leinwand, Ebenen und Luft als Tabellen. In den Spielstand kommt davon nur, was anders ist
    pub(super) fn canvas_now(&self) -> [Value; 3] {
        let Some(p) = &self.flat else { return Default::default() };
        let d = &p.desc;
        let layers: Map<String, Value> = d.layers.iter().map(|l| (l.name.clone(), json!(l))).collect();
        let airs: Map<String, Value> = d.airs.iter().enumerate().map(|(i, a)| (i.to_string(), json!(a))).collect();
        [json!(d.canvas), Value::Object(layers), Value::Object(airs)]
    }
    pub(super) fn put_canvas(&mut self, h: &Value) {
        let Some(p) = &mut self.flat else { return };
        let one = |list: &str, name: &str| h.get(list).and_then(|l| l.get(name));
        patch(&mut p.desc.canvas, h.get("canvas"), "canvas");
        for l in &mut p.desc.layers {
            let name = l.name.clone();
            patch(l, one("layers", &name), "layer");
        }
        for (i, a) in p.desc.airs.iter_mut().enumerate() {
            patch(a, one("airs", &i.to_string()), "air");
        }
    }
    /// Gelenke der Szene, die nicht mehr halten: Nummer und Namen
    pub(super) fn note_links(&self) -> Option<Value> {
        let p = self.flat.as_ref()?;
        let gone = p.desc.joints.iter().enumerate().filter(|(_, d)| !p.space.holds(d));
        let gone: Vec<_> = gone.map(|(i, d)| (i, &d.a, &d.b)).collect();
        (!gone.is_empty()).then(|| json!(gone))
    }
    pub(super) fn put_links(&mut self, gone: &Value) {
        let Some(p) = &mut self.flat else { return };
        let gone: Vec<(usize, String, String)> = serde_json::from_value(gone.clone()).unwrap_or_default();
        let Plane { desc, space, .. } = &mut **p;
        for (i, a, b) in gone {
            // Steht dort jetzt ein anderes, ist das Spiel neuer als der Spielstand
            if let Some(d) = desc.joints.get(i).filter(|d| d.a == a && d.b == b) {
                space.release(d);
            }
        }
    }
    /// Geänderte Kacheln aller Karten: Spalte, Reihe und Name, ohne Namen leer
    pub(super) fn note_maps(&self) -> Option<Value> {
        let p = self.flat.as_ref()?;
        let mut all = Map::new();
        for (i, m) in p.stage.maps.iter().enumerate() {
            let new = m.map.since(&m.first);
            if !new.is_empty() {
                all.insert(key(i, m), json!(new));
            }
        }
        (!all.is_empty()).then_some(Value::Object(all))
    }
    pub(super) fn put_maps(&mut self, all: &Value) {
        let Some(p) = &mut self.flat else { return };
        for (i, m) in p.stage.maps.iter_mut().enumerate() {
            let new = all.get(key(i, m)).and_then(|v| serde_json::from_value(v.clone()).ok());
            let new: Vec<(i32, i32, Option<String>)> = new.unwrap_or_default();
            for (x, y, n) in new {
                if let Err(e) = m.map.set(x, y, n.as_deref()) {
                    log::warn!("a saved tile does not fit this version of the game: {e:#}");
                }
            }
        }
    }
}
/// Name einer Karte, sonst ihre Stelle in der Szene
fn key(i: usize, m: &Placed) -> String {
    if m.map.name.is_empty() { format!("no. {}", i + 1) } else { m.map.name.clone() }
}
