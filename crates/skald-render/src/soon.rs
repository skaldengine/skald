use crate::{
    Rare, Renderer, Shelf, Worn,
    frame::{LandSteps, OwnSteps, part},
};
use anyhow::Result;
use skald_gpu::{Crew, Pipe, Pipelines};
use std::sync::Arc;

pub struct Soon {
    pl: Pipelines,
    shelf: Arc<Shelf>,
    crew: Arc<Crew>,
}
impl Renderer {
    pub fn soon(&self) -> Option<Soon> {
        let (shelf, _) = self.wardrobe()?;
        self.passes.there()?.rays.as_ref()?;
        let crew = Arc::new(Crew::default());
        Some(Soon { pl: self.pipelines.fork(&crew), shelf, crew })
    }
}
impl Soon {
    pub fn crew(&self) -> Arc<Crew> {
        self.crew.clone()
    }
    pub fn warm(&mut self, worn: &Worn, r: Rare) -> Result<usize> {
        if !self.shelf.wears(worn) {
            return Ok(0);
        }
        let own = self.shelf.own_for(Some(worn), self.pl.paths())?;
        self.pl.set_own(own);
        let things = OwnSteps::new(&mut self.pl, false).map(|o| o.set.step());
        let ground = LandSteps::new(&mut self.pl).filter(|_| !worn.grounds.is_empty()).map(|l| l.set.first());
        let large = r.own_rich || r.decals || r.contact;
        let mut all: Vec<Pipe> = things.iter().flat_map(|s| part(s.pair, large)).collect();
        all.extend(ground.into_iter().flat_map(|p| part(p, r.decals)));
        all.extend(things.filter(|s| s.can_lean).and_then(|s| s.lean));
        self.pl.warm(all.into_iter())
    }
}
