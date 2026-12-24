//! Was im Spielstand an keinem Ding hängt: Kamera, Stimmung, Himmel, Feuer und Wetter der Szene, und in 2D geänderte
//! Kacheln. Auch davon steht nur da, was anders ist als am Anfang.
use super::tune::Tunes;
use crate::{
    flat::Placed,
    world::{World, region},
};
use glam::Vec2;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Map, Value, json};
use std::{collections::BTreeMap, sync::Arc};

/// Hier stehen die Kacheln zwischen den Dingen einer Szene
pub(super) const MAPS: &str = "[[map]]";

/// Geänderte Werte eintragen. Passen sie nicht mehr zu dieser Fassung des Spiels, gilt die Szene
pub(super) fn patch<T: Serialize + DeserializeOwned>(to: &mut T, new: Option<&Value>, what: &str) {
    let (Some(Value::Object(new)), Ok(Value::Object(mut all))) = (new, serde_json::to_value(&*to)) else { return };
    all.extend(new.iter().map(|(k, v)| (k.clone(), v.clone())));
    match serde_json::from_value(Value::Object(all)) {
        Ok(v) => *to = v,
        Err(e) => log::warn!("the saved {what} does not fit this version of the game: {e}"),
    }
}
fn nums<const N: usize>(v: Option<&Value>) -> Option<[f32; N]> {
    v.and_then(|v| serde_json::from_value::<Vec<f32>>(v.clone()).ok()?.try_into().ok())
}

impl World {
    /// Was Skripte und die Uhr an der Szene selbst ändern
    pub(super) fn setting(&self) -> Value {
        let (s, w) = (&self.scene, &self.weather);
        let ground = json!({
            "state": w.name, "wish": w.wish, "wet": w.wet, "puddles": w.puddles, "snow_depth": w.snow_depth,
        });
        json!({"env": s.env, "sky": s.sky, "fire": s.fire, "weather": s.weather.as_ref().map(|_| ground),
            "rules": {"gravity": self.phys.rules.gravity.to_array()}})
    }
    /// Die Szene in diesem Augenblick. `was`: wie sie anfing
    pub(super) fn here(&self, was: &Value) -> Value {
        let c = &self.cam;
        let mut out = json!({
            "scene": self.scene_name,
            "cam": {"pos": c.pos.to_array(), "target": c.target.to_array(), "fov": c.fov},
        });
        if let Some(e) = self.flat.as_ref().map(|p| &p.eye) {
            out["eye"] = json!([e.at.x, e.at.y, e.zoom]);
        }
        let now = self.setting();
        for (part, now) in now.as_object().into_iter().flatten() {
            let (Some(now), Some(was)) = (now.as_object(), was.get(part)) else { continue };
            let new = now.iter().filter(|(k, v)| was.get(k.as_str()) != Some(v));
            out[part] = Value::Object(new.map(|(k, v)| (k.clone(), v.clone())).collect());
        }
        if !self.shades.all.is_empty() {
            out["shades"] = json!(*self.shades.all);
        }
        if !self.shades.waters.is_empty() {
            out["waters"] = json!(*self.shades.waters);
        }
        if let Some(m) = self.moods.note() {
            out["mood"] = m;
        }
        let pools = self.pools.note();
        if !pools.is_empty() {
            out["pools"] = json!(pools);
        }
        if !self.memory.tunes.is_silent() {
            out["music"] = json!(self.memory.tunes);
        }
        if let Some(s) = self.note_steps() {
            out["steps"] = s;
        }
        if let Some(s) = self.note_screens() {
            out["screens"] = s;
        }
        out
    }
    pub(super) fn put_here(&mut self, h: &Value) {
        let vec = |k: &str| nums::<3>(h.get("cam").and_then(|c| c.get(k)));
        if let (Some(p), Some(t)) = (vec("pos"), vec("target")) {
            (self.cam.pos, self.cam.target) = (p.into(), t.into());
        }
        if let (Some([x, y, zoom]), Some(p)) = (nums::<3>(h.get("eye")), &self.flat) {
            let mut eye = p.eye.clone();
            (eye.at, eye.zoom) = (Vec2::new(x, y), zoom.clamp(0.05, 20.0));
            self.show_eye(0, eye);
        }
        patch(&mut self.scene.env, h.get("env"), "environment");
        if let Some(m) = h.get("mood") {
            self.moods.recall(m);
        }
        if let Some(p) = h.get("pools").and_then(|p| BTreeMap::deserialize(p).ok()) {
            self.pools.recall(p);
        }
        if let Some(g) = nums::<3>(h.get("rules").and_then(|r| r.get("gravity"))) {
            self.phys.rules.gravity = g.into();
        }
        if let Some(t) = h.get("music").and_then(|t| Tunes::deserialize(t).ok()) {
            self.memory.tunes = t;
        }
        // Was nicht mehr zu einem Shader passt, überliest der Renderer
        if let Some(s) = h.get("shades").and_then(|s| serde_json::from_value(s.clone()).ok()) {
            self.shades.all = Arc::new(s);
        }
        if let Some(s) = h.get("waters").and_then(|s| serde_json::from_value(s.clone()).ok()) {
            self.shades.waters = Arc::new(s);
        }
        if let Some(s) = h.get("steps") {
            self.put_steps(s);
        }
        if let Some(s) = h.get("screens") {
            self.put_screens(s);
        }
        if let Some(s) = &mut self.scene.sky {
            patch(s, h.get("sky"), "sky");
        }
        if let Some(f) = &mut self.scene.fire {
            patch(f, h.get("fire"), "fire");
        }
        let Some(w) = h.get("weather").filter(|_| self.scene.weather.is_some()) else { return };
        if let Some(n) = w.get("state").and_then(Value::as_str)
            && let Err(e) = self.set_weather(n, 0.0)
        {
            log::warn!("the saved weather does not fit this version of the game: {e:#}");
        }
        // Das Wetter einer Gegend hat niemand gewählt. Nach ihr kommt, was vorher galt
        let wish = w.get("wish").and_then(Value::as_str).map(String::from);
        if wish.is_some() || self.weather.name.starts_with(&region::state("")) {
            self.weather.wish = wish;
        }
        let num = |k: &str| w.get(k).and_then(Value::as_f64).map(|v| v as f32);
        self.weather.ground_all(|g| {
            g.wet = num("wet").unwrap_or(g.wet).clamp(0.0, 1.0);
            g.puddles = num("puddles").unwrap_or(g.puddles).clamp(0.0, 1.0);
            g.snow_depth = num("snow_depth").unwrap_or(g.snow_depth).clamp(0.0, 0.6);
        });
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
