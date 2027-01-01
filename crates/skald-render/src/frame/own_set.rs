use super::pipes::later;
use crate::own::{LAND_STEPS, STEPS, Worn, blows};
use anyhow::Result;
use skald_gpu::{Chosen, Own, Pipe, PipeDesc, Pipelines};

pub type Pair = [Pipe; 2];

#[derive(Clone, Copy, PartialEq)]
pub enum Use {
    Things,
    Land,
}
impl Use {
    fn whole(self) -> &'static str {
        match self {
            Self::Things => "own_resolve.slang",
            Self::Land => "own_land.slang",
        }
    }
    fn chosen(self, own: &Own) -> Option<Chosen> {
        match self {
            Self::Things => own.chosen,
            Self::Land => own.ground,
        }
    }
    fn who(self) -> String {
        match self {
            Self::Things => "shaders of the game".into(),
            Self::Land => "the ground of a landscape".into(),
        }
    }
    fn step(self, pl: &mut Pipelines, file: &'static str, knows: u128) -> Step {
        let windy = self == Self::Things && blows(pl.own(), file);
        let mut later = |e| pl.later(PipeDesc::compute(file, e));
        match self {
            Self::Things => {
                let [slim, large, lean] = STEPS.map(&mut later);
                Step { pair: [slim, large], snowy: None, lean: Some(lean), can_lean: !pl.died(lean), windy, knows }
            }
            Self::Land => {
                let [slim, stuck, snowy, both] = LAND_STEPS.map(&mut later);
                Step { pair: [slim, stuck], snowy: Some([snowy, both]), lean: None, can_lean: false, windy, knows }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Step {
    pub pair: Pair,
    snowy: Option<Pair>,
    pub lean: Option<Pipe>,
    pub can_lean: bool,
    pub windy: bool,
    pub knows: u128,
}
impl Step {
    fn all(&self) -> impl Iterator<Item = Pipe> + use<> {
        self.pair.into_iter().chain(self.snowy.into_iter().flatten()).chain(self.lean)
    }
    fn when(self, snow: bool) -> Self {
        Self { pair: self.snowy.filter(|_| snow).unwrap_or(self.pair), ..self }
    }
}
#[derive(Clone, Copy)]
pub struct OwnSet {
    pub whole: Step,
    pub scene: Option<Step>,
    left: Option<Step>,
    of: &'static str,
    who: Use,
}

pub fn part(p: Pair, large: bool) -> impl Iterator<Item = Pipe> {
    p.into_iter().take(1 + large as usize)
}
fn best(all: &[(u128, bool)], seen: u128) -> (Option<usize>, usize) {
    let fits = |knows: u128| seen & !knows == 0;
    let made = all.iter().position(|(knows, made)| *made && fits(*knows));
    let wished = all.iter().position(|(knows, _)| fits(*knows)).unwrap_or(all.len() - 1);
    (made.or_else(|| all.iter().position(|a| a.1)), wished)
}

impl OwnSet {
    pub fn new(pl: &mut Pipelines, who: Use) -> Option<Self> {
        later(pl, who.whole(), if who == Use::Land { LAND_STEPS[0] } else { STEPS[0] })?;
        let chosen = who.chosen(pl.own());
        let whole = who.step(pl, who.whole(), u128::MAX);
        let scene = chosen.map(|c| who.step(pl, c.file, c.knows));
        let scene = scene.filter(|s| !s.pair.into_iter().chain(s.snowy.into_iter().flatten()).any(|p| pl.died(p)));
        Some(Self { whole, scene, left: None, of: chosen.map_or(who.whole(), |c| c.file), who })
    }
    pub fn again(pl: &mut Pipelines, who: Use) -> Option<Self> {
        let s = Self::new(pl, who)?;
        if s.scene.is_some() {
            pl.doze(s.whole.all());
        }
        Some(s)
    }
    pub fn settle(&self, pl: &mut Pipelines, old: Option<Self>) {
        let old = old.into_iter().flat_map(|o| [Some(o.whole), o.scene, o.left]).flatten();
        let gone = |s: &Step| Some(*s) != self.scene && (*s != self.whole || self.scene.is_some());
        old.filter(gone).for_each(|s| pl.rest(s.all()));
    }
    pub fn back(&self, pl: &mut Pipelines) {
        let made: Vec<_> = self.whole.all().filter(|p| pl.made(*p)).collect();
        pl.soon(made.into_iter());
    }
    pub fn when(self, snow: bool) -> Self {
        let of = |s: Step| s.when(snow);
        Self { whole: of(self.whole), scene: self.scene.map(of), left: self.left.map(of), ..self }
    }
    pub fn first(&self) -> Pair {
        self.step().pair
    }
    pub fn step(&self) -> Step {
        self.scene.unwrap_or(self.whole)
    }
    pub fn follow(&mut self, pl: &mut Pipelines) -> bool {
        if self.of == self.who.chosen(pl.own()).map_or(self.who.whole(), |c| c.file) {
            return false;
        }
        let Some(new) = Self::new(pl, self.who) else { return false };
        let gone = self.left.filter(|l| Some(*l) != new.scene);
        gone.into_iter().for_each(|l| pl.rest(l.all()));
        *self = Self { left: self.scene, ..new };
        true
    }
    pub fn spare(&self, worn: Option<&Worn>, large: bool) -> impl Iterator<Item = Pipe> + use<> {
        let other = self.scene.is_some() && worn.is_some_and(|w| !w.alone);
        part(self.whole.pair, large).filter(move |_| other)
    }
    pub fn is_ready(&self, pl: &Pipelines, large: bool) -> bool {
        [Some(self.whole), self.scene].into_iter().flatten().any(|s| part(s.pair, large).all(|p| pl.made(p)))
    }
    pub fn pick(
        &self,
        pl: &mut Pipelines,
        seen: u128,
        large: bool,
        takes: impl Fn(bool, bool) -> bool,
    ) -> Result<[Step; 2]> {
        let made = |s: &Step| part(s.pair, large).all(|p| pl.made(p));
        let all: Vec<Step> = [self.scene, self.left.filter(made), Some(self.whole)].into_iter().flatten().collect();
        let state: Vec<_> = all.iter().map(|s| (s.knows, made(s))).collect();
        let (there, wished) = best(&state, seen);
        let shown = there.filter(|k| takes(seen & !all[*k].knows == 0, *k == wished));
        if Some(wished) != shown {
            match shown {
                Some(_) => pl.first_beside(part(all[wished].pair, large)),
                None => pl.wake(|| self.who.who(), part(all[wished].pair, large))?,
            }
        }
        Ok([all[shown.unwrap_or(wished)], all[wished]])
    }
}

#[test]
fn a_picture_takes_the_smallest_program_that_knows_everything_in_it() {
    let (scene, left, whole) = (0b0011, 0b0110, u128::MAX);
    let of = |made: [bool; 3], seen| best(&[(scene, made[0]), (left, made[1]), (whole, made[2])], seen);
    assert_eq!(of([true; 3], 0b0001), (Some(0), 0));
    assert_eq!(of([true; 3], 0), (Some(0), 0), "nothing with a shader is there");
    assert_eq!(of([false, true, true], 0b0001), (Some(2), 0), "the game has just come into another scene");
    assert_eq!(of([false, true, false], 0b0010), (Some(1), 0), "the last scene had it as well");
    assert_eq!(of([true, false, true], 0b1001), (Some(2), 2), "a script brought something new");
    assert_eq!(of([true, false, false], 0b1001), (Some(0), 2), "until the large one is made");
    assert_eq!(of([false; 3], 0b0001), (None, 0));
}
