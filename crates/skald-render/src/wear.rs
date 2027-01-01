use crate::{
    AirView, Dressed, Env, Renderer, Shelf, Worn,
    frame::{LandSteps, OwnSteps, part},
    land::snow::lies,
    own::Seen,
    res::GpuMesh,
};
use anyhow::Result;
use skald_gpu::{Own, ShaderPaths};
use std::sync::Arc;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Shows {
    pub contact: bool,
    pub plan: bool,
    pub land: bool,
    pub snow: bool,
}
impl Shows {
    pub fn of(env: &Env, air: &AirView, plan: bool, land: bool) -> Self {
        Self { contact: env.contact.is_some(), plan, land, snow: lies(&air.gpu) }
    }
}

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
    pub fn is_dressed(&mut self, shows: Shows, wait: bool) -> Result<bool> {
        let (decals, own) = (self.res.has_decals(), &self.res.own);
        let (large, stuck) = (self.res.own_rich || decals || shows.contact, decals || shows.plan);
        let ground = shows.land || own.grounds();
        let lies =
            self.worn.as_ref().is_some_and(|w| !w.grounds.is_empty()) || ground && (own.grounds() || own.stickers());
        let mut first = vec![];
        if let Some(r) = self.passes.there().and_then(|p| p.rays.as_ref()).filter(|_| ground) {
            first.extend(r.geometry.ground(shows.snow, stuck).filter(|p| !self.pipelines.made(*p)));
        }
        if let Some(mut o) = self.own_steps() {
            o.follow(&mut self.pipelines);
            self.set_own_steps(o);
            let large = large || self.moves_rich(o.set.scene.map_or(u128::MAX, |s| s.knows));
            if !o.set.is_ready(&self.pipelines, large) {
                first.extend(part(o.first(), large));
            }
        }
        if let Some(mut l) = self.land_steps().filter(|_| lies) {
            l.follow(&mut self.pipelines);
            self.set_land_steps(l);
            let set = l.set.when(shows.snow);
            if !set.is_ready(&self.pipelines, stuck) {
                first.extend(part(set.first(), stuck));
            }
        }
        first.retain(|p| self.pipelines.is_asleep(*p));
        if first.is_empty() {
            return Ok(true);
        }
        if wait {
            self.pipelines.wake(|| "the shaders of the scene".into(), first.into_iter())?;
            return Ok(true);
        }
        self.pipelines.first_beside(first.into_iter());
        self.pipelines.tend();
        Ok(false)
    }
    fn moves_rich(&self, knows: u128) -> bool {
        let res = &self.res;
        let of = |m: &GpuMesh| Seen::of(&res.owned(m.material_names.iter()), res.own_whole);
        res.own.any() && res.meshes.iter().map(of).any(|s| s.rich && s.nrs & !knows == 0)
    }
    pub(crate) fn renew_own(&mut self, before: Arc<Own>) -> Result<()> {
        let (old, trodden) = (self.own_steps(), self.land_steps());
        let new = OwnSteps::again(&mut self.pipelines);
        let ground = LandSteps::again(&mut self.pipelines);
        if let Err(e) = self.pipelines.refresh() {
            self.pipelines.restore_own(before);
            old.map(|o| o.set).into_iter().chain(trodden.map(|l| l.set)).for_each(|s| s.back(&mut self.pipelines));
            self.pipelines.refresh()?;
            return Err(e);
        }
        if let Some(new) = new {
            new.set.settle(&mut self.pipelines, old.map(|o| o.set));
            self.set_own_steps(new);
        }
        if let Some(l) = ground {
            l.set.settle(&mut self.pipelines, trodden.map(|l| l.set));
            self.set_land_steps(l);
        }
        Ok(())
    }
    pub fn enlist_worn(&mut self, worn: &Worn) -> Result<()> {
        let new = self.res.own.shelf.own_for(Some(worn), self.pipelines.paths())?;
        if new.chosen.is_none() && new.ground.is_none() {
            return Ok(());
        }
        let mut all = self.pipelines.own().clone();
        all.made.extend(new.made);
        (all.chosen, all.ground) = (new.chosen, new.ground);
        self.pipelines.set_own(all);
        OwnSteps::new(&mut self.pipelines, false);
        LandSteps::new(&mut self.pipelines);
        Ok(())
    }
    fn own_steps(&self) -> Option<OwnSteps> {
        self.passes.there()?.rays.as_ref()?.geometry.own
    }
    fn land_steps(&self) -> Option<LandSteps> {
        self.passes.there()?.rays.as_ref()?.geometry.land_own
    }
    fn set_land_steps(&mut self, l: LandSteps) {
        if self.is_3d()
            && let Some(r) = &mut self.passes.rays
        {
            r.geometry.land_own = Some(l);
        }
    }
    fn set_own_steps(&mut self, o: OwnSteps) {
        if self.is_3d()
            && let Some(r) = &mut self.passes.rays
        {
            r.geometry.own = Some(o);
        }
    }
}
