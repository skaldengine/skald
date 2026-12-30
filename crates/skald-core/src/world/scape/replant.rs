use super::Scape;
use crate::{
    assets::{Assets, Height},
    world::World,
};
use anyhow::Result;
use skald_work::through;
use std::sync::Arc;

impl World {
    pub fn stands_on(&self, a: &Assets, saved: &[&str]) -> Result<bool> {
        let (Some(name), Some(s)) = (&self.scene.land, &self.scape) else { return Ok(false) };
        let of = |f: &str| Some(f.strip_prefix("lands/")?.strip_suffix(".toml")?.split('/').next()? == name);
        if !saved.iter().all(|f| of(f) == Some(true)) {
            return Ok(false);
        }
        Ok(a.kept_land(name)?.is_some_and(|c| c.has_the_ground_of(&s.country)))
    }
    pub fn replant(&mut self, a: &Assets) -> Result<bool> {
        let old = self.scape.as_ref().map(|s| s.country.clone());
        let (Some(name), Some(old)) = (self.scene.land.clone(), old) else { return Ok(self.scene.land.is_none()) };
        let new = a.land(&name)?;
        if Arc::ptr_eq(&old, &new) {
            return Ok(true);
        }
        let bound = self.asked.plants || self.ai.nav.is_some() || self.sim.is_some() || self.base.is_some();
        if bound || !new.has_the_ground_of(&old) {
            return Ok(false);
        }
        new.grow(&mut self.scene);
        through(self.load_walls(a))?;
        for m in &self.scene.grown {
            if let Some(i) = a.models.get(m).filter(|_| !self.models.contains_key(m)) {
                self.models.insert(m.clone(), i.clone());
            }
        }
        let dug = self.dug().cloned();
        let torn = Scape::torn_by(&new, dug.as_ref());
        self.height = Some(Arc::new(Height::of_land(new.clone()).with_dug(dug)));
        if let Some(s) = &mut self.scape {
            for t in std::mem::take(&mut s.trunks).values().flat_map(|c| c.bodies()) {
                self.phys.remove(t);
            }
            (s.country, s.torn) = (new, torn);
        }
        self.recall_plants();
        self.make_room();
        self.tend_trunks(true);
        Ok(true)
    }
}
