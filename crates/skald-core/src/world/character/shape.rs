//! Welches Netz eine Figur trägt und welche Aufnahmen sie kennt.
use super::super::World;
use crate::anim::Clip;
use anyhow::{Context, Result, ensure};
use std::sync::Arc;

impl World {
    /// Anderes Netz für ein Ding, etwa die zweite Gestalt eines Gegners. Eine Figur behält Haltung und Bewegung.
    pub fn set_model(&mut self, id: u32, name: &str) -> Result<()> {
        let new = self.models.get(name).with_context(|| {
            format!("The model '{name}' is not loaded. List it under preload in the scene or in game.toml.")
        })?;
        let Some(i) = self.index(id) else { return Ok(()) };
        let e = &mut self.entities[i];
        if e.char.is_some() {
            let old = self.models.get(&e.model).with_context(|| format!("The model '{}' is not loaded.", e.model))?;
            ensure!(
                old.bones.iter().map(|b| (&b.name, b.parent)).eq(new.bones.iter().map(|b| (&b.name, b.parent))),
                "The model '{name}' has a different skeleton than '{}'. A character can only change to a model with the same bones.",
                e.model
            );
        }
        if e.model != name {
            // Die Risse gehören zu den Bindungen des alten, und sein Umhang zu seinem Netz. Hat das neue einen, zieht die
            // Figur ihn noch in diesem Bild an
            self.wrecks.dents.remove(&id);
            if e.char.is_some() {
                self.cloths.list.remove(&id);
            }
        }
        e.model = name.into();
        // Hülle und Dreiecke gehören zum Modell
        if let Some(b) = e.body.as_ref().filter(|b| b.on && b.mass <= 0.0)
            && matches!(&b.desc.shape[..], "hull" | "mesh")
        {
            self.phys.place(id, &b.desc, name, b.at.0, b.at.1, b.at.2);
        }
        Ok(())
    }
    pub fn clip(&self, id: u32, name: &str) -> Result<Arc<Clip>> {
        let c = self.get(id).and_then(|e| e.char.as_ref()).context("only characters can play animations")?;
        // Ein Mitspieler klettert mit den eingebauten Haltungen
        crate::traverse::pose(&c.clips, name).with_context(|| {
            format!(
                "Animation '{name}' is missing in anims/{}.toml. Available: {:?}",
                c.desc.anims,
                c.clips.0.keys().collect::<Vec<_>>()
            )
        })
    }
}
