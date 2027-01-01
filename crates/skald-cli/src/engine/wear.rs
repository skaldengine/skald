use super::{Engine, soon::Soon};
use anyhow::Result;
use skald_core::assets::Assets;
use skald_render::{Dressed, Worn};
use std::thread::JoinHandle;

#[derive(Default)]
pub(super) struct Wearing {
    job: Option<JoinHandle<Result<Dressed>>>,
    begun: bool,
    pub soon: Soon,
}

pub(super) fn told(r: Result<Worn>) -> Option<Worn> {
    r.inspect_err(|e| log::debug!("the shaders of the scene are not known: {e:#}")).ok()
}
pub(super) fn first_worn(a: &Assets, first: &str, flat: bool) -> Option<Worn> {
    let all = if flat { a.solid_scenes() } else { vec![first.to_string()] };
    let [scene] = &all[..] else { return None };
    told(a.worn_if_cooked(scene))
}

impl Engine {
    #[cfg(feature = "dev")]
    pub(super) fn worn_now(&self) -> Option<Worn> {
        if self.game.world.borrow().is_flat() { None } else { told(self.a.worn_by(&self.scene, &self.brought)) }
    }
    pub(super) fn ask_worn(&mut self) {
        self.wearing.begun = true;
        self.wearing.job = None;
        let Some((shelf, paths)) = self.r.wardrobe().filter(|_| !self.game.world.borrow().is_flat()) else { return };
        let (a, scene, more) = (self.a.clone(), self.scene.clone(), self.brought.clone());
        let work = move || Dressed::new(shelf, a.worn_by(&scene, &more)?, &paths);
        self.wearing.job = super::ahead::aside("own shaders", work).ok();
    }
    pub(super) fn follow_worn(&mut self) -> Result<()> {
        if !self.wearing.begun {
            self.wearing.begun = true;
            if self.gentle && self.r.worn().is_none() {
                self.ask_worn();
            }
        }
        self.take_worn(!self.gentle).map(drop)
    }
    #[cfg(feature = "dev")]
    pub fn as_played(&mut self) -> Result<()> {
        if self.gentle || self.is_waiting() {
            return Ok(());
        }
        if self.r.worn().is_none() && self.wearing.job.is_none() {
            self.ask_worn();
        }
        self.dress(true).map(drop)
    }
    fn take_worn(&mut self, wait: bool) -> Result<bool> {
        let Some(job) = self.wearing.job.take_if(|j| wait || j.is_finished()) else {
            return Ok(self.wearing.job.is_none());
        };
        match super::ahead::wait(job) {
            Ok(d) => self.r.wear(d)?,
            Err(e) => log::debug!("the shaders of the scene are not known: {e:#}"),
        }
        Ok(true)
    }
    pub(super) fn dress(&mut self, wait: bool) -> Result<bool> {
        let known = self.take_worn(wait)?;
        let shows = {
            let w = self.game.world.borrow();
            (!w.is_flat()).then(|| w.shows())
        };
        Ok(known && shows.map_or(Ok(true), |s| self.r.is_dressed(s, wait))?)
    }
}
