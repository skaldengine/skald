use crate::{
    Level, Rare, Renderer, Side,
    frame::{Effects, Passes},
    sides::{effects, solid},
};
use anyhow::{Result, anyhow};
use skald_gpu::{Crew, Gpu, LOAD, Pipe, Pipelines};
use std::{
    sync::{Arc, Mutex, PoisonError},
    thread::JoinHandle,
    time::{Duration, Instant},
};

pub static GATE: Mutex<()> = Mutex::new(());

pub(crate) struct Made {
    pub passes: Passes,
    pub effects: Effects,
    spare: Vec<Pipe>,
}
pub(crate) fn make(gpu: &Arc<Gpu>, pl: &mut Pipelines, side: &Side) -> Result<Made> {
    let p = solid(gpu, pl)?;
    let effects = effects(gpu, pl)?;
    let rare = Rare { hair: side.rare.hair && side.quality.hair != Level::Off, ..side.rare };
    pl.soon(p.rare(rare).chain(p.light(&side.quality, rare.decals || rare.clear)));
    let whole = side.both || skald_files::finished();
    if let Some(r) = p.rays.as_ref().filter(|_| whole) {
        pl.soon(r.geometry.sleepers(side.land, rare));
    }
    if let Some(r) = p.raster.as_ref().filter(|_| whole) {
        pl.soon(r.expected(side.land, rare));
    }
    let spare = p.spare(rare, side.worn.as_ref()).collect();
    Ok(Made { passes: p, effects, spare })
}

pub(crate) struct Workshop {
    job: JoinHandle<Result<(Pipelines, Made)>>,
    crew: Arc<Crew>,
    since: Instant,
}
impl Workshop {
    pub fn open(gpu: &Arc<Gpu>, pl: &Pipelines, side: &Side) -> Result<Self> {
        let crew = Arc::new(Crew::calm(rayon::current_num_threads()));
        let (gpu, mut pl, side) = (gpu.clone(), pl.fork(&crew), side.clone());
        if gpu.draws_with_rays() {
            pl.begin_rays();
        }
        let work = move || {
            drop(GATE.lock().unwrap_or_else(PoisonError::into_inner));
            let made = make(&gpu, &mut pl, &side)?;
            pl.whole()?;
            Ok((pl, made))
        };
        LOAD.expect_shaders();
        let job = std::thread::Builder::new().name("workshop".into()).stack_size(8 << 20).spawn(work)?;
        Ok(Self { job, crew, since: Instant::now() })
    }
}

impl Renderer {
    pub fn is_coming(&self) -> bool {
        self.workshop.is_some()
    }
    pub fn has_programs(&self) -> bool {
        self.workshop.as_ref().is_none_or(|w| w.job.is_finished())
    }
    pub fn hurry(&self) {
        self.workshop.iter().for_each(|w| w.crew.hurry());
    }
    pub fn leave(&self) {
        self.workshop.iter().for_each(|w| w.crew.end());
        self.ahead.iter().for_each(|a| a.crew.end());
    }
    pub fn receive(&mut self, limit: Duration) -> Result<bool> {
        let end = Instant::now().checked_add(limit);
        while self.workshop.is_some() && (!self.has_programs() || self.gpu.is_warming()) {
            if end.is_some_and(|e| Instant::now() >= e) {
                return Ok(false);
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        let Some(w) = self.workshop.take() else { return Ok(false) };
        let made = w.job.join().unwrap_or_else(|_| Err(anyhow!("preparing the 3D side crashed")));
        match made.and_then(|(pl, made)| self.pipelines.absorb(pl).map(|_| made)) {
            Ok(m) => {
                self.effects = Some(m.effects);
                self.set_3d(m.passes);
                if self.live {
                    self.pipelines.beside(m.spare.into_iter());
                }
                log::info!("The 3D side was prepared beside the menu in {:.1} s", w.since.elapsed().as_secs_f32());
                Ok(true)
            }
            Err(e) => {
                log::warn!(
                    "The 3D side could not be prepared beside the menu, it is made when a scene needs it: {e:#}"
                );
                Ok(false)
            }
        }
    }
}
