//! Wie weit das Laden ist. Einer für alle, denn es lädt immer nur eines zur Zeit.
use std::sync::atomic::{AtomicU32, Ordering};

/// Fertige Stücke und wie viele es werden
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
/// Fortschritt für den Ladebalken. Die Shader entstehen neben allem anderen und zählen für sich.
pub struct Load {
    stage: AtomicU32,
    part: Part,
    shaders: Part,
}
pub static LOAD: Load = Load { stage: AtomicU32::new(0), part: Part::new(), shaders: Part::new() };
/// Anteil der Shader am Balken
const SHADERS: f32 = 0.3;
/// Wo jeder Abschnitt des übrigen Ladens beginnt
const FROM: [f32; 6] = [0.0, 0.05, 0.05, 0.5, 1.0, 1.0];

impl Load {
    /// 0 Start, 2 Modelle, 3 Texturen, 4 alles da
    pub fn begin(&self, stage: u32, total: usize) {
        if stage == 0 {
            self.shaders.begin(1);
        }
        self.part.begin(total);
        self.stage.store(stage.min(4), Ordering::Relaxed);
    }
    pub fn step(&self) {
        self.part.0.fetch_add(1, Ordering::Relaxed);
    }
    pub(crate) fn begin_shaders(&self, total: usize) {
        self.shaders.begin(total);
        // Nichts zu tun heißt fertig
        self.shaders.0.store((total == 0) as u32, Ordering::Relaxed);
    }
    pub(crate) fn shader(&self) {
        self.shaders.0.fetch_add(1, Ordering::Relaxed);
    }
    /// Woran es gerade liegt (1: nur noch an den Shadern, sonst wie bei [`Self::begin`]) und der Anteil 0 bis 1
    pub fn get(&self) -> (u32, f32) {
        let (s, shaders) = (self.stage.load(Ordering::Relaxed) as usize, self.shaders.share());
        let rest = FROM[s] + (FROM[s + 1] - FROM[s]) * self.part.share();
        let stage = if s == 4 && shaders < 1.0 { 1 } else { s as u32 };
        (stage, shaders * SHADERS + rest * (1.0 - SHADERS))
    }
}

#[test]
fn shaders_count_beside_everything_else() {
    let l = Load { stage: AtomicU32::new(0), part: Part::new(), shaders: Part::new() };
    l.begin(0, 1);
    assert_eq!(l.get(), (0, 0.0));
    l.begin_shaders(4);
    (0..2).for_each(|_| l.shader());
    l.begin(4, 1);
    let (stage, share) = l.get();
    assert!(stage == 1 && (share - 0.85).abs() < 1e-5, "{stage} {share}");
    (0..2).for_each(|_| l.shader());
    assert_eq!(l.get(), (4, 1.0));
}
