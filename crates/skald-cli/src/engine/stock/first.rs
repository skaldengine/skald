use super::{
    super::{detail::Gaze, load::USUAL, supply::Job},
    FIRST, Stock,
};
use anyhow::Result;
use skald_core::world::World;
use skald_gpu::{Gpu, LOAD};
use skald_render::Renderer;
use std::time::{Duration, Instant};

impl Stock {
    pub fn load_ahead(&self) {
        let sets = self.need.sets.iter().map(|n| Job::Set(n.clone(), FIRST)).collect();
        self.supply.wish(sets, Default::default());
    }
    pub fn load_first(&mut self, r: &mut Renderer, flat: bool) -> Result<()> {
        let (mut jobs, sets) = (self.meshes(r, &self.need), self.sets(r, &self.need).into_iter());
        let (models, warming) = (jobs.len(), r.gpu.is_warming());
        LOAD.begin(2, models + sets.len());
        if warming {
            jobs.clear();
        }
        jobs.extend(sets.map(|j| if let Job::Set(n, _) = j { Job::Set(n, FIRST) } else { j }));
        self.bring(r, jobs)?;
        if warming {
            self.late = flat && models > 0 && !warms_soon(&r.gpu);
            if !flat {
                while !r.gpu.warmed(USUAL) {}
            }
            let models = if self.late { vec![] } else { self.meshes(r, &self.need) };
            self.bring(r, models)?;
        }
        self.lacking.forbid(&self.need, r.res.edition())
    }
    fn bring(&mut self, r: &mut Renderer, jobs: Vec<Job>) -> Result<()> {
        self.supply.wish(jobs, r.res.names());
        while !self.supply.idle() {
            self.receive(r, Duration::from_millis(200), 64)?;
        }
        Ok(())
    }
    pub fn load_sets(
        &mut self,
        r: &mut Renderer,
        w: &World,
        g: &Gaze,
        limit: Duration,
        busy: &dyn Fn() -> bool,
    ) -> Result<()> {
        self.supply.aside();
        self.look(r, w, g, 1);
        LOAD.begin(3, self.sets(r, &self.need).len() + self.finer(r).len());
        while busy() {
            if self.fill(r, w, g, Duration::from_millis(40))? {
                return Ok(());
            }
        }
        self.fill(r, w, g, limit).map(drop)
    }
}

fn warms_soon(gpu: &Gpu) -> bool {
    let begin = Instant::now();
    while !gpu.warmed(Duration::from_millis(20)) {
        if LOAD.first() || begin.elapsed() > USUAL {
            return false;
        }
    }
    true
}
