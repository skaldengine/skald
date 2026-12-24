//! Schritte des Spiels mit eigenem Speicher, `[[compute]]`: Beschreibung aus der Szene, Werte auch aus Skripten.
mod asked;

use super::World;
use crate::scene::SceneDesc;
use anyhow::{Context, Result, anyhow};
use asked::Question;
use serde_json::{Value, json};
use skald_render::{ComputeDesc, Hook, Shade, Shelf};
use std::sync::Arc;

#[derive(Default)]
pub struct Steps {
    pub compute: Arc<Vec<ComputeDesc>>,
    /// Zellen, die Skripte lesen wollen
    asked: Vec<Question>,
}
impl Steps {
    pub(super) fn new(s: &SceneDesc) -> Self {
        Self { compute: Arc::new(s.compute.clone()), asked: vec![] }
    }
    pub(super) fn fit(&self, shelf: &Shelf) -> Result<()> {
        self.compute.iter().try_for_each(|d| {
            shelf.fits(Hook::Cell, &d.shader, &d.values).with_context(|| format!("[[compute]] '{}'", d.name))
        })
    }
}

impl World {
    /// Die Szene hat andere Schritte bekommen, z. B. im Editor
    pub fn set_steps(&mut self, s: &SceneDesc) -> Result<()> {
        let new = Steps::new(s);
        new.fit(&self.shades.shelf)?;
        self.scene.compute.clone_from(&s.compute);
        self.steps = new;
        Ok(())
    }
    fn compute_at(&self, name: &str) -> Result<usize> {
        self.steps.compute.iter().position(|d| d.name == name).with_context(|| {
            let all: Vec<_> = self.steps.compute.iter().map(|d| d.name.as_str()).collect();
            let has = if all.is_empty() { "none".into() } else { all.join(", ") };
            anyhow!("the scene '{}' has no [[compute]] called '{name}'. It has: {has}", self.scene_name)
        })
    }
    /// Werte dieses Schritts, wie sie gerade gelten
    pub fn compute_values(&self, name: &str) -> Result<&Shade> {
        Ok(&self.steps.compute[self.compute_at(name)?].values)
    }
    /// Genannte Werte ändern sich, leer gibt die der Szene zurück
    pub fn set_compute(&mut self, name: &str, new: Shade) -> Result<()> {
        let k = self.compute_at(name)?;
        self.shades.shelf.fits(Hook::Cell, &self.steps.compute[k].shader, &new)?;
        let base = self.scene.compute.get(k).map(|d| &d.values);
        let d = &mut Arc::make_mut(&mut self.steps.compute)[k];
        if new.is_empty() {
            d.values = base.cloned().unwrap_or_default();
        }
        d.values.extend(new);
        Ok(())
    }
    /// Für den Spielstand: was Skripte an den Schritten geändert haben
    pub(crate) fn note_steps(&self) -> Option<Value> {
        let new = self.steps.compute.iter().zip(&self.scene.compute).filter(|(d, s)| d.values != s.values);
        let all: serde_json::Map<_, _> = new.map(|(d, _)| (d.name.clone(), json!(d.values))).collect();
        (!all.is_empty()).then(|| json!({ "compute": all }))
    }
    /// Was nicht mehr zu dieser Fassung des Spiels passt, fällt weg
    pub(crate) fn put_steps(&mut self, all: &Value) {
        for (name, v) in all.get("compute").and_then(Value::as_object).into_iter().flatten() {
            let new = serde_json::from_value(v.clone()).map_err(anyhow::Error::from);
            if let Err(e) = new.and_then(|v| self.set_compute(name, v)) {
                log::warn!("the saved values of [[compute]] '{name}' do not fit this version of the game: {e:#}");
            }
        }
    }
}
