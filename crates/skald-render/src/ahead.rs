use crate::{
    MaterialDesc, Rare, Renderer,
    frame::coming,
    own::{ShaderFile, Shelf, Worn},
    workshop::GATE,
};
use anyhow::{Result, anyhow};
use skald_gpu::{Crew, Pipelines};
use std::{
    sync::{Arc, PoisonError},
    thread::JoinHandle,
    time::Instant,
};

pub(crate) struct Ahead {
    job: JoinHandle<Result<Pipelines>>,
    pub crew: Arc<Crew>,
    shelf: Shelf,
    worn: Option<Worn>,
    since: Instant,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Awaited {
    pub programs: Vec<&'static str>,
    pub seconds: f32,
}

impl Renderer {
    pub fn look_ahead(
        &mut self,
        own: &[ShaderFile],
        mats: &[(String, MaterialDesc)],
        worn: Option<Worn>,
        files: bool,
    ) -> Result<()> {
        if !self.is_3d() {
            return Ok(());
        }
        let shelf = Shelf::load(own);
        let same = self.ahead.as_ref().map_or_else(|| self.res.own.shelf.suits(mats), |a| a.shelf == shelf);
        if same && !files {
            return Ok(());
        }
        let since = self.ahead.take().map_or_else(Instant::now, |old| {
            old.crew.end();
            old.since
        });
        let crew = Arc::new(Crew::calm(rayon::current_num_threads()));
        let (mut pl, mut new, old) = (self.pipelines.fork(&crew), shelf.clone(), self.res.own.shelf.clone());
        let rare = Rare { contact: self.needed.contact, ..Rare::of(mats) };
        let land = self.passes.rays.as_ref().map(|r| r.geometry.has_land(&self.pipelines));
        let wears = worn.clone();
        let work = move || {
            drop(GATE.lock().unwrap_or_else(PoisonError::into_inner));
            new.sift(pl.paths());
            new.newly(&old)?;
            pl.set_own(new.own_for(wears.as_ref(), pl.paths())?);
            if let Some(land) = land {
                coming(&mut pl, rare, land);
            }
            pl.whole()?;
            Ok(pl)
        };
        let job = std::thread::Builder::new().name("ahead".into()).stack_size(8 << 20).spawn(work)?;
        self.ahead = Some(Ahead { job, crew, shelf, worn, since });
        Ok(())
    }
    pub fn awaited(&mut self) -> Option<Awaited> {
        let a = self.ahead.take_if(|a| a.job.is_finished());
        let Some(a) = a else {
            let a = self.ahead.as_ref()?;
            return Some(Awaited { programs: a.crew.left(), seconds: a.since.elapsed().as_secs_f32() });
        };
        match a.job.join().unwrap_or_else(|_| Err(anyhow!("preparing the shaders crashed"))) {
            Ok(pl) => {
                self.pipelines.store(pl);
                self.worn = a.worn.or(self.worn.take());
            }
            Err(e) => log::debug!("the shaders were not prepared beside the game: {e:#}"),
        }
        None
    }
}
