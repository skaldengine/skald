use super::{
    geometry::Geometry,
    own_set::{OwnSet, Pair, Use, part},
};
use crate::own::{Seen, Worn};
use anyhow::Result;
use skald_gpu::{Gpu, Pipe, Pipelines};

#[derive(Clone, Copy)]
pub struct OwnSteps {
    pub gather: Pipe,
    pub set: OwnSet,
    pub shown: Pair,
    pub lean: Option<Pipe>,
    pub windy: bool,
    pub wished: Option<Pipe>,
}

impl OwnSteps {
    pub fn new(pl: &mut Pipelines, now: bool) -> Option<Self> {
        let set = OwnSet::new(pl, Use::Things)?;
        if now && !pl.made(set.whole.pair[0]) {
            pl.soon(set.first().into_iter().take(1));
        }
        Some(Self::of(pl, set))
    }
    fn of(pl: &mut Pipelines, set: OwnSet) -> Self {
        let gather = pl.compute("geometry.slang", "own_gather");
        Self { gather, set, shown: set.first(), lean: None, windy: set.step().windy, wished: None }
    }
    pub fn again(pl: &mut Pipelines) -> Option<Self> {
        let set = OwnSet::again(pl, Use::Things)?;
        pl.soon(set.first().into_iter().take(1));
        Some(Self::of(pl, set))
    }
    pub fn first(&self) -> Pair {
        self.set.first()
    }
    pub fn follow(&mut self, pl: &mut Pipelines) {
        if self.set.follow(pl) {
            *self = Self::of(pl, self.set);
        }
    }
    pub fn spare(&self, worn: Option<&Worn>, large: bool) -> impl Iterator<Item = Pipe> + use<> {
        self.set.spare(worn, large)
    }
    pub fn choose(&mut self, pl: &mut Pipelines, seen: Seen, large: bool, gentle: bool) -> Result<u128> {
        let both = large || seen.rich && self.set.is_ready(pl, true);
        let [step, wished] = self.set.pick(pl, seen.nrs, both, |_, right| gentle || right)?;
        let bare = step.can_lean && seen.bare;
        let wanted = step.lean.filter(|p| bare && !pl.made(*p) && step == wished);
        let rich = Some(wished.pair[1]).filter(|_| seen.rich);
        let more = rich.into_iter().chain(wanted);
        match gentle {
            true => pl.first_beside(more),
            false => pl.wake(|| "shaders of the game".into(), more)?,
        }
        let first = part(wished.pair, large || seen.rich).find(|p| !pl.made(*p));
        self.wished = first.or(wanted).filter(|p| !pl.made(*p));
        (self.shown, self.windy) = (step.pair, step.windy);
        self.lean = step.lean.filter(|p| bare && seen.nrs & !step.knows == 0 && pl.made(*p));
        Ok(step.knows)
    }
}

impl Geometry {
    pub fn want_own(&mut self, pl: &mut Pipelines) -> Result<()> {
        match &mut self.own {
            Some(o) => o.follow(pl),
            None => {
                self.own = OwnSteps::new(pl, true);
                if self.own.is_some() {
                    pl.refresh()?;
                }
            }
        }
        Ok(())
    }
    pub fn choose_own(&mut self, pl: &mut Pipelines, seen: Seen, large: bool, gentle: bool) -> Result<u128> {
        self.own.as_mut().map_or(Ok(u128::MAX), |o| o.choose(pl, seen, large, gentle))
    }
    pub fn allow_own(&mut self, gpu: &Gpu, res: [u32; 2]) -> Result<()> {
        self.sieve.allow_own(gpu, res, self.own.is_some_and(|o| o.lean.is_some()))
    }
}
