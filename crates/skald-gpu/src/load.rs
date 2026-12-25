//! Wie weit das Laden ist. Einer für alle, denn es lädt immer nur eines zur Zeit.
use parking_lot::Mutex;
use std::{
    sync::atomic::{AtomicU32, Ordering},
    time::Instant,
};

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
/// Die Shader zählen nach ihrer Größe: Beim ersten Start dauern ein paar davon so lange wie alle anderen zusammen
struct Shaders {
    total: u64,
    done: u64,
    /// Woran gerade jemand sitzt: Größe und seit wann
    now: Vec<(u64, Instant)>,
    /// Der Treiber hat noch nichts davon je gesehen
    first: bool,
}
impl Shaders {
    const fn new() -> Self {
        Self { total: 1, done: 0, now: vec![], first: false }
    }
    fn share(&self) -> f32 {
        // Wie lange einer noch braucht, sagt niemand. Der Balken nähert sich nur dem Ende
        let part = |(w, t): &(u64, Instant)| *w as f32 * (1.0 - SLOW / (SLOW + t.elapsed().as_secs_f32()));
        ((self.done as f32 + self.now.iter().map(part).sum::<f32>()) / self.total as f32).min(1.0)
    }
}
/// Nach so vielen Sekunden gilt ein Shader, der noch entsteht, als halb fertig
const SLOW: f32 = 12.0;

/// Fortschritt für den Ladebalken. Die Shader entstehen neben allem anderen und zählen für sich.
pub struct Load {
    stage: AtomicU32,
    part: Part,
    shaders: Mutex<Shaders>,
}
pub static LOAD: Load = Load::new();
/// Anteil der Shader am Balken, und wenn der Treiber sie alle erst übersetzen muss
const SHADERS: [f32; 2] = [0.3, 0.85];
/// Wo jeder Abschnitt des übrigen Ladens beginnt
const FROM: [f32; 6] = [0.0, 0.05, 0.05, 0.5, 1.0, 1.0];

impl Load {
    const fn new() -> Self {
        Self { stage: AtomicU32::new(0), part: Part::new(), shaders: Mutex::new(Shaders::new()) }
    }
    /// 0 Start, 2 Modelle, 3 Texturen, 4 alles da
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
    /// `total`: Größe aller zusammen, 0: Es gibt nichts zu tun
    pub(crate) fn begin_shaders(&self, total: u64, first: bool) {
        let mut s = self.shaders.lock();
        // Was einmal beim ersten Mal war, bleibt es bis zum nächsten Laden, sonst spränge der Balken
        let first = first || s.first;
        *s = Shaders { total: total.max(1), done: (total == 0) as u64, first, ..Shaders::new() };
    }
    /// Einen davon übersetzen
    pub(crate) fn shader<T>(&self, size: u64, f: impl FnOnce() -> T) -> T {
        let me = (size, Instant::now());
        self.shaders.lock().now.push(me);
        let r = f();
        let mut s = self.shaders.lock();
        s.now.iter().position(|n| *n == me).map(|i| s.now.swap_remove(i));
        s.done += size;
        r
    }
    /// Übersetzt der Treiber gerade alles zum ersten Mal? Das dauert, und danach nie wieder
    pub fn first(&self) -> bool {
        self.shaders.lock().first
    }
    /// Woran es gerade liegt (1: nur noch an den Shadern, sonst wie bei [`Self::begin`]) und der Anteil 0 bis 1
    pub fn get(&self) -> (u32, f32) {
        let (shaders, first) = {
            let s = self.shaders.lock();
            (s.share(), s.first)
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
    l.begin_shaders(400, false);
    l.shader(200, || assert!(l.get().1 < 0.01));
    l.begin(4, 1);
    let (stage, share) = l.get();
    assert!(stage == 1 && (share - 0.85).abs() < 1e-5, "{stage} {share}");
    l.shader(200, || ());
    assert_eq!(l.get(), (4, 1.0));
    // Beim ersten Start sind sie fast alles
    l.begin(0, 1);
    l.begin_shaders(100, true);
    l.begin(4, 1);
    assert!(l.first() && (l.get().1 - 0.15).abs() < 1e-3);
    l.begin_shaders(0, false);
    assert_eq!(l.get(), (4, 1.0));
    l.begin(0, 1);
    assert!(!l.first());
}
