use super::{Game, code, game::build};
use crate::{
    assets::{Assets, Needs},
    world::World,
};
use anyhow::{Context, Result};
use skald_render::WaterSet;
use std::{
    sync::{Arc, OnceLock},
    thread::JoinHandle,
};

pub(super) struct Next {
    pub scene: String,
    pub ahead: Arc<Ahead>,
    pub job: JoinHandle<Result<World>>,
}
#[derive(Default)]
pub(super) struct Ahead {
    pub need: OnceLock<Needs>,
    pub zones: OnceLock<Needs>,
    pub water: OnceLock<Arc<WaterSet>>,
}
impl Next {
    pub fn begin(a: &Assets, scene: String, seed: u64) -> Result<Self> {
        a.text(&format!("scenes/{scene}.toml")).with_context(|| format!("world:prepare(\"{scene}\")"))?;
        let (a, s) = (a.clone(), scene.clone());
        let ahead = Arc::new(Ahead::default());
        let told = ahead.clone();
        let job = std::thread::Builder::new().name("next scene".into()).stack_size(8 << 20);
        let work = move || {
            let _ = told.need.set(a.needs(Some(&s))?);
            let w = build(&a, &s, seed)?;
            let _ = (told.water.set(w.water.clone()), told.zones.set(w.zone_needs().0));
            code::warm(&a.packs);
            Ok(w)
        };
        Ok(Self { scene, ahead, job: job.spawn(work)? })
    }
}
impl Game {
    pub fn preparing(&self) -> Option<&str> {
        self.next.as_ref().map(|n| &n.scene[..])
    }
    pub(super) fn prepare(&mut self, a: &Assets, scene: &str, seed: u64) -> Result<()> {
        if self.preparing() != Some(scene) {
            self.next = Some(Next::begin(a, scene.into(), seed)?);
        }
        Ok(())
    }
    pub(super) fn is_prepared(&self) -> bool {
        self.next.as_ref().is_some_and(|n| n.job.is_finished())
    }
    pub fn upcoming(&self) -> Option<&Needs> {
        self.next.as_ref()?.ahead.need.get()
    }
    pub fn upcoming_zones(&self) -> Option<&Needs> {
        self.next.as_ref()?.ahead.zones.get()
    }
    pub fn water_ahead(&self) -> Option<Arc<WaterSet>> {
        let next = self.next.as_ref().and_then(|n| n.ahead.water.get().cloned());
        next.or_else(|| self.world.borrow().water_ahead().cloned())
    }
}
