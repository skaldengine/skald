use super::{
    Engine,
    ahead::{aside, wait},
    wear::told,
};
use anyhow::Result;
use skald_core::files;
use skald_gpu::{Crew, humble};
use std::{sync::Arc, thread::JoinHandle};

#[derive(Default)]
pub(super) struct Soon {
    crew: Option<Arc<Crew>>,
    job: Option<JoinHandle<Result<usize>>>,
}
impl Drop for Soon {
    fn drop(&mut self) {
        self.crew.iter().for_each(|c| c.end());
    }
}
impl Soon {
    pub fn is_begun(&self) -> bool {
        self.crew.is_some()
    }
    pub fn done(&mut self) -> Option<usize> {
        let job = self.job.take_if(|j| j.is_finished())?;
        wait(job).inspect_err(|e| log::debug!("the shaders of other scenes are not prepared: {e:#}")).ok()
    }
}

impl Engine {
    pub(super) fn follow_soon(&mut self) {
        if !self.game.world.borrow().is_flat() && self.scene != self.a.info.start {
            self.wearing.soon = Soon::default();
            return;
        }
        if let Some(n) = self.wearing.soon.done().filter(|n| *n > 0) {
            log::info!("{n} shaders of other scenes were prepared beside '{}'", self.scene);
        }
        let idle = self.gentle && self.r.is_3d() && !self.is_waiting() && !self.r.pipelines.has_beside();
        if idle && files::finished() && !self.wearing.soon.is_begun() {
            self.foresee();
        }
    }
    pub(super) fn foresee(&mut self) {
        let Some(mut next) = self.r.soon() else { return };
        let (a, now, crew) = (self.a.clone(), self.scene.clone(), next.crew());
        let work = move || {
            humble();
            let mut n = 0;
            for s in a.solid_scenes().into_iter().filter(|s| *s != now) {
                if let Some(w) = told(a.worn_if_cooked(&s)) {
                    n += next.warm(&w, a.rare(&[s]))?;
                }
            }
            Ok(n)
        };
        self.wearing.soon = Soon { crew: Some(crew), job: aside("soon", work).ok() };
    }
}
