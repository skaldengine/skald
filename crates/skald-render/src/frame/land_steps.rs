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
    pub snow: bool,
    pub snows: bool,
    pub cut: bool,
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
    fn choose(&mut self, pl: &mut Pipelines, t: Trodden, snowy: bool, gentle: bool) -> Result<()> {
        let set = self.set.when(snowy);
        let [step, wished] = set.pick(pl, t.nrs, t.stuck, |fits, right| if gentle { fits } else { right })?;
        self.shown = step.pair;
        self.wished = part(wished.pair, t.stuck).find(|p| !pl.made(*p));
        Ok(())
    }
}

fn shows_snow(lies: bool, made: [bool; 2], calm: bool) -> bool {
    let waits = calm && !made[lies as usize] && made[!lies as usize];
    lies != waits
}

impl Geometry {
    pub fn want_land(&mut self, pl: &mut Pipelines, t: Trodden, gentle: bool) -> Result<()> {
        match &mut self.land_own {
            _ if !t.own => {}
            Some(l) => l.follow(pl),
            None => self.land_own = LandSteps::new(pl),
        }
        let own = self.land_own.filter(|_| t.own);
        let made = [false, true].map(|snow| {
            let ready = part(self.land[snow as usize], t.stuck).all(|p| pl.made(p));
            ready && own.is_none_or(|l| l.set.when(snow).is_ready(pl, t.stuck))
        });
        let right = own.map(|l| l.set.when(t.snow).first()).into_iter().chain([self.land[t.snow as usize]]);
        let comes = right.flat_map(|p| part(p, t.stuck)).any(|p| pl.is_begun(p) || pl.is_in_line(p));
        self.snowy = shows_snow(t.snow, made, gentle && (comes || !t.cut));
        let next = if self.snowy == t.snow { t.snows.then_some(true) } else { Some(t.snow) };
        if let Some(snow) = next {
            let first = own.map(|l| l.set.when(snow).first()).into_iter().chain([self.land[snow as usize]]);
            let first = first.flat_map(|p| part(p, t.stuck));
            if self.snowy == t.snow { pl.first_beside(first) } else { pl.lacking_beside(first) }
        }
        let snowy = self.snowy;
        pl.wake(|| "a landscape".into(), part(self.land[snowy as usize], t.stuck))?;
        self.land_own.as_mut().filter(|_| t.own).map_or(Ok(()), |l| l.choose(pl, t, snowy, gentle))
    }
    pub fn has_land(&self, pl: &Pipelines) -> bool {
        self.land.iter().any(|l| pl.made(l[0])) || self.land_own.is_some_and(|l| l.set.is_ready(pl, false))
    }
}

#[test]
fn snow_comes_and_goes_without_a_picture_that_waits() {
    assert!(shows_snow(true, [false, false], true), "a land that begins white is white at once");
    assert!(!shows_snow(true, [true, false], true) && shows_snow(true, [true, false], false));
    assert!(shows_snow(true, [true, true], true) && !shows_snow(false, [true, true], true));
    assert!(shows_snow(false, [false, true], true), "the last snow has gone before the other program is made");
}
