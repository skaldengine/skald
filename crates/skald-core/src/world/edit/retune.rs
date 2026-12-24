//! Mitten im Spiel: Was die Szene neben ihren Dingen zeigt, gilt nach einer Änderung im Text sofort.
use super::{super::World, plan::hash};
use crate::scene::SceneDesc;
use anyhow::Result;

impl World {
    /// `old` ist der Text davor, `new` steht schon auf dem Boden, siehe [`World::lift`]. Was ein Skript an Licht, Uhrzeit
    /// und Feuer geändert hat, bleibt, solange es niemand im Text ändert. Was nicht passt, bleibt, wie es war
    pub fn retune(&mut self, old: &SceneDesc, new: &SceneDesc) -> Result<()> {
        let mut bad = vec![];
        if new.env != old.env {
            match self.moods.check_env(&new.env) {
                Ok(()) => self.scene.env.clone_from(&new.env),
                Err(e) => bad.push(e),
            }
        }
        if hash(&new.sky) != hash(&old.sky) {
            self.scene.sky.clone_from(&new.sky);
        }
        if hash(&new.fire) != hash(&old.fire) {
            self.scene.fire = new.fire.clone();
        }
        self.scene.light.clone_from(&new.light);
        self.scene.mist.clone_from(&new.mist);
        self.scene.indoor.clone_from(&new.indoor);
        match new.mood.iter().try_for_each(|m| self.moods.check(&m.mood)) {
            Ok(()) => self.scene.mood.clone_from(&new.mood),
            Err(e) => bad.push(e),
        }
        self.retune_yard(new);
        if new.compute != self.scene.compute {
            bad.extend(self.set_steps(new).err());
        }
        if new.screen != self.scene.screen {
            bad.extend(self.set_screens(new).err());
        }
        if hash(&new.decal) != hash(&self.scene.decal) {
            match new.decal.iter().try_for_each(|d| self.check_decal(d)) {
                Ok(()) => {
                    self.scene.decal.clone_from(&new.decal);
                    self.collect_decals();
                    self.hand_on_decals();
                }
                Err(e) => bad.push(e),
            }
        }
        if hash(&new.water) != hash(&self.scene.water) {
            self.scene.water.clone_from(&new.water);
            bad.extend(self.tend_water(true, true).err());
            bad.extend(self.check_waters().err());
        }
        bad.into_iter().next().map_or(Ok(()), Err)
    }
}
