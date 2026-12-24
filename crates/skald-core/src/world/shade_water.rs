//! Shader des Spiels auf Gewässern: ob sie passen, und Werte aus Skripten.
use super::{World, shade::put};
use anyhow::{Context, Result, ensure};
use skald_render::{Hook, Shade, WaterDesc};

impl World {
    /// Passen die Gewässer der Szene und ihres Landes zu ihren Shadern?
    pub(super) fn check_waters(&self) -> Result<()> {
        let shelf = &self.shades.shelf;
        let fit = |w: &WaterDesc| shelf.fits(Hook::Water, &w.shader, &w.values);
        for w in &self.scene.water {
            fit(w).with_context(|| format!("scenes/{}.toml, [[water]] '{}'", self.scene_name, w.name))?;
        }
        let Some(s) = &self.scape else { return Ok(()) };
        s.country.waters.every().try_for_each(|w| {
            fit(w).with_context(|| format!("lands/{}.toml, the water of '{}'", s.country.name, w.name))
        })
    }
    /// Genannte Werte dieses Gewässers ändern sich, leer gibt die der Szene zurück
    pub fn shade_water(&mut self, name: &str, new: Shade) -> Result<()> {
        let w = self.water.list.iter().find(|w| w.name == name);
        let w = w.with_context(|| format!("there is no [[water]] called '{name}' here"))?;
        ensure!(!w.shader.is_empty(), "[[water]] '{name}' has no shader of the game. Add `shader = \"name\"` to it");
        self.shades.shelf.fits(Hook::Water, &w.shader, &new)?;
        put(&mut self.shades.waters, name, new);
        Ok(())
    }
}
