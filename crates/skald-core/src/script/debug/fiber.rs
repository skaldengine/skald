use super::{
    super::{Game, Script, game::Mark},
    desk,
    pace::Go,
};
use crate::{assets::Assets, input::Input};
use anyhow::Result;
use corosensei::{Coroutine, CoroutineResult, Yielder, stack::DefaultStack};
use std::{
    cell::{Cell, RefCell},
    ptr::null,
};

const SIZE: usize = 16 << 20;

type Bed = Yielder<(), ()>;
type Line = Coroutine<(), (), Box<(Game, Result<()>)>>;

thread_local! {
    static BED: Cell<*const Bed> = const { Cell::new(null()) };
    static SPARE: RefCell<Option<DefaultStack>> = const { RefCell::new(None) };
}
struct Lies(*const Bed);
impl Lies {
    fn on(bed: *const Bed) -> Self {
        Self(BED.replace(bed))
    }
}
impl Drop for Lies {
    fn drop(&mut self) {
        BED.set(self.0);
    }
}

pub(in crate::script) fn inside() -> bool {
    !BED.get().is_null()
}
pub(super) fn rest() {
    let bed = BED.get();
    if bed.is_null() {
        return;
    }
    let _none = Lies::on(null());
    unsafe { (*bed).suspend(()) };
}

pub struct Held(Option<Line>);
pub enum Turn {
    Done(Result<()>),
    Stopped(Held),
}

pub fn turn(game: &mut Game, a: &Assets, input: Input, out: [u32; 2]) -> Turn {
    let stack = || SPARE.take().or_else(|| DefaultStack::new(SIZE).ok());
    let Some(stack) = (desk::attached() && !inside() && game.script.is_watched()).then(stack).flatten() else {
        return Turn::Done(game.tick(a, input, out));
    };
    desk::with(|d| d.last.borrow_mut().clear());
    let echo = game.echo();
    let work = Box::new((std::mem::replace(game, echo), a.clone(), input));
    let line = Coroutine::with_stack(stack, move |bed: &Bed, ()| {
        let _lies = Lies::on(bed);
        let (mut own, a, input) = *work;
        let done = own.tick(&a, input, out);
        Box::new((own, done))
    });
    Held(Some(line)).resume(game)
}

impl Held {
    pub fn go(self, game: &mut Game, go: Go) -> Turn {
        desk::with(|d| d.go.set(go));
        self.resume(game)
    }
    pub fn finish(self, game: &mut Game) -> Result<()> {
        desk::with(|d| {
            d.quietly(|| match self.go(game, Go::On) {
                Turn::Done(r) => r,
                Turn::Stopped(_) => Ok(()),
            })
        })
    }
    fn resume(mut self, game: &mut Game) -> Turn {
        let Some(line) = &mut self.0 else { return Turn::Done(Ok(())) };
        match line.resume(()) {
            CoroutineResult::Yield(()) => Turn::Stopped(self),
            CoroutineResult::Return(both) => {
                let (own, done) = *both;
                *game = own;
                SPARE.set(self.0.take().map(Coroutine::into_stack));
                Turn::Done(done)
            }
        }
    }
}
impl Drop for Held {
    fn drop(&mut self) {
        let Some(line) = &mut self.0 else { return };
        desk::with(|d| {
            d.go.set(Go::On);
            d.quietly(|| while !line.done() && line.resume(()).as_yield().is_some() {});
        });
    }
}

impl Game {
    fn echo(&self) -> Self {
        let scene = self.world.borrow().scene_name.clone();
        Self {
            world: self.world.clone(),
            script: self.script.echo(),
            replay: Default::default(),
            bot: self.bot.clone(),
            mark: Mark { frame: 0, scene, store: Default::default(), settings: Default::default() },
            next: None,
            net: None,
            rolled: Default::default(),
            changes: self.changes,
        }
    }
}
impl Script {
    fn is_watched(&self) -> bool {
        self.probe.is_some()
    }
}
