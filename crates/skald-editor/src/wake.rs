use crate::editor::Editor;
use egui::Context;
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

const BREATH: Duration = Duration::from_secs(4);

type Hook = Box<dyn Fn() + Send + Sync>;

static HOOK: OnceLock<Hook> = OnceLock::new();
static NEWS: AtomicBool = AtomicBool::new(false);

pub fn by(hook: Hook) {
    let _ = HOOK.set(hook);
}
pub fn now() {
    if let Some(hook) = HOOK.get() {
        hook();
    }
}
pub fn draw() {
    if !NEWS.swap(true, Ordering::Relaxed) {
        now();
    }
}
pub fn news() -> bool {
    NEWS.swap(false, Ordering::Relaxed)
}
pub fn watch(ctx: &Context) {
    let own = std::thread::current().id();
    ctx.set_request_repaint_callback(move |_| {
        if std::thread::current().id() != own {
            draw();
        }
    });
}

impl Editor {
    pub fn waits(&self) -> bool {
        self.library.busy() || self.shaders.proof.busy() || self.sync.waits()
    }
    pub fn breathes(&self) -> bool {
        self.prefs.realtime || self.look.breath.is_some_and(|end| Instant::now() < end)
    }
    pub fn breathe(&mut self) {
        self.look.breath = Some(Instant::now() + BREATH);
    }
    pub fn scene_key(&self) -> u64 {
        let l = &self.look;
        let mut h = DefaultHasher::new();
        format!("{:?} {:?}", l.view(), l.show).hash(&mut h);
        (l.size, self.play.on(), l.debug, l.side.map(|s| s.axis())).hash(&mut h);
        let shows = l.film.is_some() || l.stage.is_some();
        shows.then_some(self.sequence.time.to_bits()).hash(&mut h);
        self.prefs.snap_move.to_bits().hash(&mut h);
        if l.show.outline {
            let one = |mark: (u32, u32)| {
                let mut h = DefaultHasher::new();
                mark.hash(&mut h);
                h.finish()
            };
            self.marks().into_iter().map(one).fold(0, u64::wrapping_add).hash(&mut h);
        }
        h.finish()
    }
}
