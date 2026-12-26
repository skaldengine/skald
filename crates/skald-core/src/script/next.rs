use super::{Game, boot::raise, code};
use crate::{
    assets::{Assets, Needs},
    world::World,
};
use anyhow::{Context, Result};
use skald_render::WaterSet;
use skald_work::{Aside, aside_in_pieces, rest};
use std::sync::{Arc, OnceLock};

pub(super) struct Next {
    pub scene: String,
    pub ahead: Arc<Ahead>,
    pub job: Aside<Result<Box<World>>>,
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
        let work = make(a, s, seed, ahead.clone());
        Ok(Self { scene, ahead, job: aside_in_pieces("next scene", work) })
    }
}
async fn make(a: Assets, scene: String, seed: u64, told: Arc<Ahead>) -> Result<Box<World>> {
    let _ = told.need.set(a.find_needs(Some(&scene)).await?);
    rest().await;
    let w = raise(&a, &scene, seed).await?;
    let _ = (told.water.set(w.water.clone()), told.zones.set(w.zone_needs().0));
    rest().await;
    code::warm(&a.packs).await;
    Ok(w)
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
