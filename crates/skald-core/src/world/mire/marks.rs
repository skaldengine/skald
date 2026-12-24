//! Spuren, die bleiben: Jeder Abdruck kommt ins Bild und ins Gedächtnis. Von dort holt ihn,
//! wer später wiederkommt, und der Spielstand.
use crate::world::World;
use anyhow::{Context, Result};
use glam::Vec3;
use serde_json::{Value, json};
use skald_render::{Marks, Stamp};
use std::sync::{Arc, Mutex};

impl World {
    /// Füße, Räder, Loses und Skripte drücken etwas in den Boden
    pub(crate) fn stamp(&mut self, s: Stamp) {
        self.stamps.push(s);
        // Beim Nachrechnen eines Netzspiels sind die Spuren schon da, und ohne Bild sieht sie niemand
        if self.fx.muted || self.blind {
            return;
        }
        let heal = self.scape.as_ref().map_or(0.0, |k| {
            let c = &k.country;
            let any = c.land.desc.ground.iter().any(|g| g.heal > 0.0);
            if any { c.heal(Vec3::new(s.pos[0], 0.0, s.pos[1]), self.dug().map(|d| &**d)) } else { 0.0 }
        });
        self.mire.marks.lock().unwrap().press(s, heal);
    }
    /// Für das Bild der ersten Kamera vergeht dabei die Zeit, in der sich Spuren füllen, genau wie auf der Karte
    pub(in crate::world) fn marks(&self, snowfall: f32) -> Arc<Mutex<Marks>> {
        if self.panes.now == 0 {
            self.mire.marks.lock().unwrap().pass(self.dt.max(1e-4), snowfall);
        }
        self.mire.marks.clone()
    }
    /// Gegrabenes und Spuren in den Spielstand
    pub(crate) fn keep_ground(&mut self) {
        self.keep_dug();
        let b = self.mire.marks.lock().unwrap().pack();
        if b.is_empty() {
            return self.forget_tracks();
        }
        let kept = self.store.entry("_tracks").or_insert_with(|| json!({}));
        if let Some(kept) = kept.as_object_mut() {
            kept.insert(self.scene_name.clone(), json!(crate::save::text(&b)));
        }
        self.store_dirty = true;
    }
    /// Im Spielstand steht nichts davon. Was gerade zu sehen ist, bleibt
    pub(crate) fn forget_ground(&mut self) {
        self.forget_dug();
        self.forget_tracks();
    }
    fn forget_tracks(&mut self) {
        let gone = self.store.get_mut("_tracks").and_then(Value::as_object_mut).map(|all| {
            all.remove(&self.scene_name);
            all.is_empty()
        });
        if gone == Some(true) {
            self.store.remove("_tracks");
        }
    }
    pub(crate) fn recall_ground(&mut self) -> Result<()> {
        self.recall_dug()?;
        let old = self.store.get("_tracks").and_then(|f| f.get(&self.scene_name)).and_then(Value::as_str);
        let old = old.map(|t| crate::save::bytes(t).and_then(|b| Marks::unpack(&b))).transpose();
        self.forget_tracks();
        if let Some(m) = old.context("the tracks of this save")? {
            self.mire.marks = Arc::new(Mutex::new(m));
        }
        Ok(())
    }
}
