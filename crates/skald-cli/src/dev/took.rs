use crate::engine::Engine;
use skald_work::{Steps, free, lanes::worked};
use std::{
    sync::atomic::Ordering::Relaxed,
    time::{Duration, Instant},
};

const LONG: f32 = 2.0;

pub(super) struct Took {
    begun: Instant,
    worked: Duration,
    waits: u64,
}
pub(super) struct Spent {
    pub all: f32,
    pub worked: f32,
    pub card: f32,
    pub free: u64,
    pub memory: (u64, u64),
}
impl Took {
    pub fn begin(e: &Engine) -> Self {
        Self { begun: Instant::now(), worked: worked(), waits: e.gpu.waits.load(Relaxed) }
    }
    pub fn ms(&self) -> f32 {
        self.begun.elapsed().as_secs_f32() * 1000.0
    }
    pub fn spent(&self, e: &Engine) -> Spent {
        let worked = worked().saturating_sub(self.worked).as_secs_f32();
        let card = e.gpu.waits.load(Relaxed).saturating_sub(self.waits) as f32 / 1e6;
        let memory = if e.gpu.is_paper() { (0, 0) } else { e.gpu.memory() };
        Spent { all: self.begun.elapsed().as_secs_f32(), worked, card, free: free(), memory }
    }
}
impl Spent {
    pub fn told(&self, rested: f32, steps: &Steps, anew: Option<&str>) -> String {
        let mut s = format!("in {:.2} s, {rested:.2} s after the first change of a file", self.all);
        let steps = steps.listed();
        if !steps.is_empty() {
            s += &format!(": {steps}");
        }
        if let Some(why) = anew {
            s += &format!(". The world was made again: {why}");
        }
        s += &format!(". The processor worked {:.2} s, ", self.worked);
        s += &format!("Skald waited {:.2} s for the graphics card", self.card);
        if self.free != u64::MAX {
            s += &format!(", {} MB of memory are free", self.free >> 20);
        }
        if self.memory.1 > 0 {
            s += &format!(", graphics memory {} of {} MB", self.memory.0 >> 20, self.memory.1 >> 20);
        }
        if self.is_held_up() {
            s += ". Most of that time Skald waited for the computer: for memory, for the disk or for other programs";
        }
        s
    }
    fn is_held_up(&self) -> bool {
        self.all >= LONG && self.worked + self.card < self.all * 0.5
    }
}

#[test]
fn a_slow_reload_says_what_it_waited_for() {
    let of = |all: f32, worked: f32, card: f32| {
        let spent = Spent { all, worked, card, free: 900 << 20, memory: (700 << 20, 8000 << 20) };
        spent.told(0.13, &Steps::new(), Some("a script reads or changes env.fog"))
    };
    let usual = of(0.7, 0.1, 0.0);
    assert_eq!(
        usual,
        "in 0.70 s, 0.13 s after the first change of a file. The world was made again: a script reads or changes \
         env.fog. The processor worked 0.10 s, Skald waited 0.00 s for the graphics card, 900 MB of memory are free, \
         graphics memory 700 of 8000 MB"
    );
    assert!(of(28.0, 3.0, 0.1).ends_with("for the disk or for other programs"));
    assert!(!of(28.0, 27.0, 0.1).contains("Most of") && !of(28.0, 1.0, 26.0).contains("Most of"));
}
