mod shaders;

use parking_lot::Mutex;
use shaders::Shaders;
pub(crate) use shaders::expected;
use std::{
    sync::atomic::{AtomicU32, Ordering},
    time::Instant,
};

struct Part(AtomicU32, AtomicU32);
impl Part {
    const fn new() -> Self {
        Self(AtomicU32::new(0), AtomicU32::new(1))
    }
    fn begin(&self, total: usize) {
        self.0.store(0, Ordering::Relaxed);
        self.1.store(total.max(1) as u32, Ordering::Relaxed);
    }
    fn share(&self) -> f32 {
        (self.0.load(Ordering::Relaxed) as f32 / self.1.load(Ordering::Relaxed) as f32).min(1.0)
    }
}

pub struct Load {
    stage: AtomicU32,
    part: Part,
    shaders: Mutex<Shaders>,
}
pub static LOAD: Load = Load::new();
const SHADERS: [f32; 2] = [0.3, 0.85];
const FROM: [f32; 6] = [0.0, 0.05, 0.05, 0.5, 1.0, 1.0];

impl Load {
    const fn new() -> Self {
        Self { stage: AtomicU32::new(0), part: Part::new(), shaders: Mutex::new(Shaders::new()) }
    }
    pub fn begin(&self, stage: u32, total: usize) {
        if stage == 0 {
            *self.shaders.lock() = Shaders::new();
        }
        self.part.begin(total);
        self.stage.store(stage.min(4), Ordering::Relaxed);
    }
    pub fn step(&self) {
        self.part.0.fetch_add(1, Ordering::Relaxed);
    }
    pub(crate) fn begin_shaders(&self, all: Vec<f32>, hands: usize, sure: bool, first: bool) {
        let mut s = self.shaders.lock();
        if all.is_empty() && s.has_begun() {
            return;
        }
        let first = first || s.first;
        *s = Shaders::of(all, hands, sure, Instant::now());
        s.first = first;
    }
    pub fn expect_shaders(&self) {
        self.begin_shaders(vec![1.0], 1, false, false);
    }
    pub(crate) fn found(&self, expected: f32) {
        self.shaders.lock().found(expected);
    }
    pub(crate) fn hands(&self, hands: usize) {
        self.shaders.lock().hands = hands.max(1);
    }
    pub(crate) fn shader<T>(&self, expected: f32, f: impl FnOnce() -> T) -> T {
        let begin = Instant::now();
        self.shaders.lock().start(expected, begin);
        let r = f();
        self.shaders.lock().end(expected, begin, Instant::now());
        r
    }
    pub fn left(&self) -> Option<f32> {
        self.shaders.lock().left(Instant::now())
    }
    pub(crate) fn is_busy(&self) -> bool {
        self.shaders.lock().is_busy()
    }
    pub fn first(&self) -> bool {
        self.shaders.lock().first
    }
    pub fn get(&self) -> (u32, f32) {
        let (shaders, first) = {
            let s = self.shaders.lock();
            (s.share(Instant::now()), s.first)
        };
        let (s, weight) = (self.stage.load(Ordering::Relaxed) as usize, SHADERS[first as usize]);
        let rest = FROM[s] + (FROM[s + 1] - FROM[s]) * self.part.share();
        let stage = if s == 4 && shaders < 1.0 { 1 } else { s as u32 };
        (stage, shaders * weight + rest * (1.0 - weight))
    }
}

#[test]
fn shaders_count_beside_everything_else() {
    let l = Load::new();
    l.begin(0, 1);
    assert_eq!(l.get(), (0, 0.0));
    l.begin_shaders(vec![20.0; 2], 1, true, false);
    l.shader(20.0, || assert!(l.get().1 < 0.01));
    l.begin(4, 1);
    let (stage, share) = l.get();
    assert!(stage == 1 && (share - 0.85).abs() < 1e-3, "{stage} {share}");
    l.shader(20.0, || ());
    assert_eq!(l.get(), (4, 1.0));
    l.begin(0, 1);
    l.begin_shaders(vec![10.0], 1, true, true);
    l.begin(4, 1);
    assert!(l.first() && (l.get().1 - 0.15).abs() < 1e-3);
    l.begin_shaders(vec![], 1, true, false);
    assert_eq!(l.get().0, 1, "nothing new to do does not end what is under way");
    l.shader(10.0, || ());
    assert_eq!(l.get(), (4, 1.0));
    l.begin(0, 1);
    l.begin_shaders(vec![], 1, true, false);
    l.begin(4, 1);
    assert_eq!(l.get(), (4, 1.0));
    l.begin_shaders(vec![3.0, 1.0], 1, true, false);
    l.found(3.0);
    assert!((l.get().1 - 0.925).abs() < 1e-3 && l.left().is_none(), "what the driver knew says nothing about time");
    l.begin(0, 1);
    assert!(!l.first());
}
