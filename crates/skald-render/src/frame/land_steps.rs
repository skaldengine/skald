use super::{
    geometry::Geometry,
    own_set::{OwnSet, Pair, Use, part},
};
use anyhow::Result;
use skald_gpu::{Pipe, Pipelines};

#[derive(Clone, Copy)]
pub struct LandSteps {
    pub set: OwnSet,
    pub shown: Pair,
    pub wished: Option<Pipe>,
}
#[derive(Clone, Copy)]
pub struct Trodden {
    pub own: bool,
    pub stuck: bool,
    pub nrs: u128,
}

impl LandSteps {
    pub fn new(pl: &mut Pipelines) -> Option<Self> {
        OwnSet::new(pl, Use::Land).map(Self::of)
    }
    pub fn again(pl: &mut Pipelines) -> Option<Self> {
        OwnSet::again(pl, Use::Land).map(Self::of)
    }
    fn of(set: OwnSet) -> Self {
        Self { set, shown: set.first(), wished: None }
    }
    pub fn follow(&mut self, pl: &mut Pipelines) {
        if self.set.follow(pl) {
            *self = Self::of(self.set);
        }
    }
    fn choose(&mut self, pl: &mut Pipelines, nrs: u128, stuck: bool, gentle: bool) -> Result<()> {
        let [step, wished] = self.set.pick(pl, nrs, stuck, |fits, right| if gentle { fits } else { right })?;
        self.shown = step.pair;
        self.wished = part(wished.pair, stuck).find(|p| !pl.made(*p));
        Ok(())
    }
}

impl Geometry {
    pub fn want_land(&mut self, pl: &mut Pipelines, t: Trodden, gentle: bool) -> Result<()> {
        pl.wake(|| "a landscape".into(), part(self.land, t.stuck))?;
        if !t.own {
            return Ok(());
        }
        match &mut self.land_own {
            Some(l) => l.follow(pl),
            None => self.land_own = LandSteps::new(pl),
        }
        self.land_own.as_mut().map_or(Ok(()), |l| l.choose(pl, t.nrs, t.stuck, gentle))
    }
    pub fn has_land(&self, pl: &Pipelines) -> bool {
        pl.made(self.land[0]) || self.land_own.is_some_and(|l| l.set.is_ready(pl, false))
    }
}
