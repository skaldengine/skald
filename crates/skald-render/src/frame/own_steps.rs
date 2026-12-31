use super::pipes::later;
use crate::own::Worn;
use anyhow::Result;
use skald_gpu::{Pipe, PipeDesc, Pipelines};

const WHOLE: &str = "own_resolve.slang";
type Pair = [Pipe; 2];

#[derive(Clone, Copy, PartialEq)]
struct Step {
    pair: Pair,
    knows: u128,
}
#[derive(Clone, Copy)]
pub struct OwnSteps {
    pub gather: Pipe,
    whole: Step,
    scene: Option<Step>,
    left: Option<Step>,
    pub shown: Pair,
}

fn part(p: Pair, large: bool) -> impl Iterator<Item = Pipe> {
    p.into_iter().take(1 + large as usize)
}
fn best(all: &[(u128, bool)], seen: u128) -> (Option<usize>, usize) {
    let fits = |knows: u128| seen & !knows == 0;
    let made = all.iter().position(|(knows, made)| *made && fits(*knows));
    let wished = all.iter().position(|(knows, _)| fits(*knows)).unwrap_or(all.len() - 1);
    (made.or_else(|| all.iter().position(|a| a.1)), wished)
}

impl OwnSteps {
    pub fn new(pl: &mut Pipelines, now: bool) -> Option<Self> {
        let [slim, large] = [later(pl, WHOLE, "resolve_own")?, later(pl, WHOLE, "resolve_own_large")?];
        let whole = Step { pair: [slim, large], knows: u128::MAX };
        let step = |file| ["resolve_own", "resolve_own_large"].map(|e| pl.later(PipeDesc::compute(file, e)));
        let scene = pl.own().chosen.map(|c| (c.file, c.knows));
        let scene = scene.map(|(file, knows)| (step(file), knows)).map(|(pair, knows)| Step { pair, knows });
        let first = scene.unwrap_or(whole).pair;
        if now && !pl.made(slim) {
            pl.soon(first.into_iter().take(1));
        }
        Some(Self { gather: pl.compute("geometry.slang", "own_gather"), whole, scene, left: None, shown: first })
    }
    pub fn again(pl: &mut Pipelines) -> Option<Self> {
        let s = Self::new(pl, false)?;
        if s.scene.is_some() {
            pl.doze(s.whole.pair.into_iter());
        }
        pl.soon(s.first().into_iter().take(1));
        Some(s)
    }
    pub fn settle(self, pl: &mut Pipelines, old: Option<Self>) -> Self {
        let old = old.into_iter().flat_map(|o| [Some(o.whole), o.scene, o.left]).flatten();
        let gone = |s: &Step| Some(*s) != self.scene && (*s != self.whole || self.scene.is_some());
        old.filter(gone).for_each(|s| pl.rest(s.pair.into_iter()));
        self
    }
    pub fn back(self, pl: &mut Pipelines) {
        let made: Vec<_> = self.whole.pair.into_iter().filter(|p| pl.made(*p)).collect();
        pl.soon(made.into_iter());
    }
    pub fn first(&self) -> Pair {
        self.scene.unwrap_or(self.whole).pair
    }
    pub fn follow(&mut self, pl: &mut Pipelines) {
        let file = |p: Pipe, pl: &Pipelines| pl.desc(p).file;
        let now = pl.own().chosen.map_or(WHOLE, |c| c.file);
        if file(self.first()[0], pl) == now {
            return;
        }
        let Some(new) = Self::new(pl, false) else { return };
        let gone = self.left.filter(|l| Some(*l) != new.scene);
        gone.into_iter().for_each(|l| pl.rest(l.pair.into_iter()));
        *self = Self { left: self.scene, ..new };
    }
    pub fn spare(&self, worn: Option<&Worn>, large: bool) -> impl Iterator<Item = Pipe> + use<> {
        let other = self.scene.is_some() && worn.is_some_and(|w| !w.alone);
        part(self.whole.pair, large).filter(move |_| other)
    }
    pub fn is_ready(&self, pl: &Pipelines, large: bool) -> bool {
        [Some(self.whole), self.scene].into_iter().flatten().any(|s| part(s.pair, large).all(|p| pl.made(p)))
    }
    pub fn choose(&mut self, pl: &mut Pipelines, seen: u128, large: bool, gentle: bool) -> Result<u128> {
        let made = |s: &Step| part(s.pair, large).all(|p| pl.made(p));
        let all: Vec<Step> = [self.scene, self.left.filter(made), Some(self.whole)].into_iter().flatten().collect();
        let state: Vec<_> = all.iter().map(|s| (s.knows, made(s))).collect();
        let (there, wished) = best(&state, seen);
        let fits = |k: usize| seen & !all[k].knows == 0;
        let shown = there.filter(|k| gentle || fits(*k));
        if Some(wished) != shown {
            match shown {
                Some(_) => pl.first_beside(part(all[wished].pair, large)),
                None => pl.wake(|| "shaders of the game".into(), part(all[wished].pair, large))?,
            }
        }
        let shown = all[shown.unwrap_or(wished)];
        self.shown = shown.pair;
        Ok(shown.knows)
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
