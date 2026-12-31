use crate::{Dressed, Renderer, Shelf, Worn, frame::OwnSteps};
use anyhow::Result;
use skald_gpu::{Own, ShaderPaths};
use std::sync::Arc;

impl Renderer {
    pub fn wardrobe(&self) -> Option<(Arc<Shelf>, ShaderPaths)> {
        let shelf = &self.res.own.shelf;
        shelf.is_solid().then(|| (shelf.clone(), self.pipelines.paths().clone()))
    }
    pub fn worn(&self) -> Option<&Worn> {
        self.worn.as_ref()
    }
    pub fn wear(&mut self, d: Dressed) -> Result<()> {
        if !self.res.own.shelf.wears(&d.worn) {
            self.worn = Some(d.worn);
            return Ok(());
        }
        let mut own = d.own;
        if !Arc::ptr_eq(&d.shelf, &self.res.own.shelf) {
            own = self.res.own.shelf.own_for(Some(&d.worn), self.pipelines.paths())?;
        }
        self.worn = Some(d.worn);
        if own != *self.pipelines.own() {
            self.pipelines.set_own(own);
        }
        Ok(())
    }
    pub fn is_dressed(&mut self, wait: bool) -> Result<bool> {
        let large = self.res.own_rich || self.res.has_decals();
        let Some(mut o) = self.own_steps() else { return Ok(true) };
        o.follow(&mut self.pipelines);
        self.set_own_steps(o);
        if o.is_ready(&self.pipelines, large) {
            return Ok(true);
        }
        let first = o.first().into_iter().take(1 + large as usize);
        if wait {
            self.pipelines.wake(|| "the shaders of the scene".into(), first)?;
            return Ok(true);
        }
        self.pipelines.first_beside(first);
        self.pipelines.tend();
        Ok(false)
    }
    pub(crate) fn renew_own(&mut self, before: Arc<Own>) -> Result<()> {
        let old = self.own_steps();
        let new = OwnSteps::again(&mut self.pipelines);
        if let Err(e) = self.pipelines.refresh() {
            self.pipelines.restore_own(before);
            old.into_iter().for_each(|o| o.back(&mut self.pipelines));
            self.pipelines.refresh()?;
            return Err(e);
        }
        if let Some(new) = new {
            let new = new.settle(&mut self.pipelines, old);
            self.set_own_steps(new);
        }
        Ok(())
    }
    pub fn enlist_worn(&mut self, worn: &Worn) -> Result<()> {
        let new = self.res.own.shelf.own_for(Some(worn), self.pipelines.paths())?;
        if new.chosen.is_none() {
            return Ok(());
        }
        let mut all = self.pipelines.own().clone();
        all.made.extend(new.made);
        all.chosen = new.chosen;
        self.pipelines.set_own(all);
        OwnSteps::new(&mut self.pipelines, false);
        Ok(())
    }
    fn own_steps(&self) -> Option<OwnSteps> {
        self.passes.there()?.rays.as_ref()?.geometry.own
    }
    fn set_own_steps(&mut self, o: OwnSteps) {
        if self.is_3d()
            && let Some(r) = &mut self.passes.rays
        {
            r.geometry.own = Some(o);
        }
    }
}
