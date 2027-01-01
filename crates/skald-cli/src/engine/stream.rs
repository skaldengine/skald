use super::{Engine, detail::Gaze};
use anyhow::Result;
use skald_core::assets::{Needs, is_outlook};
use skald_gpu::Swapchain;
use skald_render::{FlatView, Overlay, View};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

impl Engine {
    pub(super) fn follow_needs(&mut self) {
        if let Some(w) = self.game.water_ahead()
            && !self.flood.as_ref().is_some_and(|f| Arc::ptr_eq(f, &w))
        {
            self.r.expect_water(&w);
            self.flood = Some(w);
        }
        let w = self.game.world.borrow();
        let (zones, coming) = (w.zone_key(), self.game.upcoming().and(self.game.preparing()));
        let far = self.game.upcoming().is_some() as u8 + self.game.upcoming_zones().is_some() as u8;
        if (zones, far, coming) == (self.key.0, self.key.1, self.key.2.as_deref()) {
            return;
        }
        self.key = (zones, far, coming.map(String::from));
        skald_gpu::mark("entering or leaving", "a zone", Instant::now(), 0);
        let (mut need, mut next) = w.zone_needs();
        need.add(&self.base);
        if let (Some(n), Some(name)) = (self.game.upcoming(), self.game.preparing()) {
            next.add(n);
            self.game.upcoming_zones().into_iter().for_each(|n| next.add(n));
            self.ahead = Some((name.into(), self.game.preparing_with().to_vec(), n.clone()));
        }
        self.stock.enter(need, next);
        let new = self.stock.learn(&self.a);
        if !new.is_empty()
            && let Err(e) = self.r.res.learn(new)
        {
            log::warn!("The zones have no far view: {e:#}");
        }
        if self.gentle && w.cut && self.stock.lacks(&self.r) {
            self.waiting = Some(Instant::now());
            self.stock.calm(false);
        }
    }
    pub(super) fn renew_needs(&mut self, base: Needs) {
        self.base = base;
        self.key = Default::default();
        self.follow_needs();
        self.ask_worn();
    }
    #[cfg(feature = "dev")]
    pub fn drop_unmade(&mut self, gone: &std::collections::BTreeSet<&String>) {
        let used = [&self.stock.need.models, &self.stock.next.models];
        let unmade = |id: u32| self.r.res.meshes[id as usize].material_names.iter().any(|m| gone.contains(m));
        let all = self.r.res.mesh_ids.iter().filter(|(n, id)| !used.iter().any(|u| u.contains(*n)) && unmade(**id));
        for n in all.map(|(n, _)| n.clone()).collect::<Vec<_>>() {
            self.r.res.drop_mesh(&n);
        }
    }
    #[cfg(feature = "dev")]
    pub(super) fn suits(&self, need: &Needs) -> Result<()> {
        let names = self.r.res.names();
        let own = need.models.iter().filter(|m| !is_outlook(m));
        let lacks: Vec<_> = own.filter_map(|m| names.lacks(m, &self.a.models.get(m)?.materials)).collect();
        anyhow::ensure!(lacks.is_empty(), "{}", lacks.join("\n"));
        Ok(())
    }
    #[cfg(feature = "dev")]
    pub fn know(&mut self, models: &std::collections::BTreeSet<String>) -> Result<()> {
        for n in self.a.recut() {
            self.r.res.drop_mesh(&n);
        }
        self.a.load_infos(models)
    }
    #[cfg(feature = "dev")]
    pub fn replant(&mut self, biomes: &[&str]) -> Result<bool> {
        let models = self.a.biome_models(biomes)?;
        self.a.load_infos(&models)?;
        if !self.game.world.borrow_mut().replant(&self.a)? {
            return Ok(false);
        }
        if self.game.world.borrow().scene.grown.iter().any(|m| !self.base.models.contains(m)) {
            let need = self.a.needs_for(&self.scene, &self.brought)?;
            self.a.load_infos(&need.models)?;
            self.suits(&need)?;
            self.renew_needs(need);
            self.stock.fill_missing(&mut self.r)?;
            self.r.res.commit()?;
        }
        Ok(true)
    }
    pub(super) fn follow_scene(&mut self) -> Result<()> {
        let (now, more, moved) = {
            let mut w = self.game.world.borrow_mut();
            (w.scene_name.clone(), w.scene.brought.clone(), w.moved.take())
        };
        self.follow_worn()?;
        let changed = std::mem::replace(&mut self.changes, self.game.changes) != self.game.changes;
        self.young = changed && moved.is_none();
        if self.young {
            self.backlog.clear();
        }
        if (&now, &more) == (&self.scene, &self.brought) && moved.is_none() {
            if changed {
                self.slots.clear(&self.r);
                self.r.trail_fresh = true;
            }
            self.follow_needs();
            return Ok(());
        }
        let base = match self.ahead.take().filter(|a| (&a.0, &a.1) == (&now, &more)) {
            Some((_, _, n)) => n,
            None => self.a.needs_for(&now, &more)?,
        };
        self.a.load_infos(&base.models)?;
        self.a.upload_example(&mut self.r, &now)?;
        (self.scene, self.brought) = (now, more);
        skald_gpu::mark("changing the scene to", self.scene.as_str(), Instant::now(), 0);
        self.renew_needs(base);
        self.waiting = Some(Instant::now());
        match &moved {
            Some(m) => {
                self.r.shift(m.shift);
                self.slots.rename(&m.ids, &self.r);
                self.stock.fill_missing(&mut self.r)?;
                self.waiting = None;
            }
            None => {
                self.slots.clear(&self.r);
                self.r.restart();
                self.stock.calm(false);
                self.stock.make_room(&mut self.r);
                if !self.gentle {
                    self.gpu.flush();
                    self.wait(Duration::MAX)?;
                }
            }
        }
        Ok(())
    }
    pub fn just_began(&self) -> bool {
        self.young
    }
    pub(super) fn keeps_old(&mut self, shown: bool) -> bool {
        let keeps = std::mem::take(&mut self.young) && shown;
        self.leap |= keeps;
        keeps
    }
    #[cfg(feature = "dev")]
    pub fn arrive(&mut self, limit: Duration) -> Result<bool> {
        self.wait(limit)?;
        Ok(self.waiting.is_none())
    }
    pub(super) fn wait(&mut self, limit: Duration) -> Result<()> {
        let Some(begin) = self.waiting else { return Ok(()) };
        let there = self.receive_side(if limit == Duration::MAX { limit } else { Duration::ZERO })?;
        let done = {
            let w = self.game.world.borrow();
            let g = Gaze::new(&w.cam, self.size[1], self.r.quality.textures).all(&w);
            self.stock.fill(&mut self.r, &w, &g, limit)?
        };
        let dressed = there && self.dress(limit == Duration::MAX)?;
        if !done || !dressed {
            return Ok(());
        }
        self.waiting = None;
        (self.fresh, self.rests) = (true, false);
        self.stock.calm(self.gentle);
        self.game.world.borrow_mut().cut = true;
        self.r.trail_fresh = true;
        self.report(&format!("Scene '{}' loaded after {:.1} s", self.scene, begin.elapsed().as_secs_f32()));
        Ok(())
    }
    fn report(&self, what: &str) {
        let (used, total) = self.gpu.memory();
        log::info!("{what}, graphics memory {} of {} MB", used >> 20, total >> 20);
    }
    pub(super) fn draw_waiting(
        &mut self,
        begin: Instant,
        swap: Option<&Swapchain>,
        top: Option<&mut dyn Overlay>,
    ) -> Result<bool> {
        let flat = self.ready_side()?;
        let mut w = self.game.world.borrow_mut();
        let (k, x) = (self.stock.share(&self.r), w.ui.width / 2.0 - 160.0);
        let show = (begin.elapsed().as_secs_f32() - 0.6).clamp(0.0, 1.0);
        let old = std::mem::take(&mut w.ui.items);
        w.ui.rect(x, 1000.0, 320.0, 2.0, [0.5, 0.5, 0.5, 0.25 * show], 1.0, 0.0);
        w.ui.rect(x, 1000.0, (320.0 * k).max(2.0), 2.0, [0.93, 0.85, 0.7, 0.9 * show], 1.0, 0.0);
        let v = View {
            fade: 0.0,
            cut: true,
            dt: 1.0 / 60.0,
            ui: std::mem::replace(&mut w.ui.items, old),
            flat: flat.then(|| Box::new(FlatView::empty(self.size))),
            ..Default::default()
        };
        self.r.render_with(&v, self.size, swap, top)
    }
}
