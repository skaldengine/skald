//! Arbeit eines Bildes auf mehrere Kerne verteilen. Wer etwas verteilt, rechnet selbst mit: Kommt niemand zu Hilfe,
//! dauert es so lange wie ohne. Eigene Threads und nicht die von rayon, denn dort hinge ein Bild hinter einer Textur,
//! die gerade ausgepackt wird. Das Ergebnis darf nie davon abhängen, wer was gerechnet hat: Jedes Stück schreibt nur
//! zu sich selbst.
use crate::{
    Clock, Instant, lanes,
    scope::{current, helped},
};
use std::{
    any::Any,
    cell::Cell,
    panic::{AssertUnwindSafe, catch_unwind, resume_unwind},
    sync::{
        Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError,
        atomic::{AtomicU64, AtomicUsize, Ordering::*},
    },
    thread::Thread,
    time::Duration,
};

/// So lange wartet ein Helfer wach auf das nächste Stück, danach legt er sich schlafen. In einem Bild folgt oft gleich
/// noch etwas, und Aufwecken dauert auf Windows 10 bis 50 µs
const AWAKE: Duration = Duration::from_micros(40);

struct Job {
    /// Lebt, solange der Auftraggeber wartet, siehe `run`
    call: *const (dyn Fn(usize) + Sync),
    len: usize,
    grain: usize,
    /// Nächstes freies Stück
    next: AtomicUsize,
    /// Helfer, die gerade daran rechnen
    inside: AtomicUsize,
    /// Ihre Zeit zusammen (ns)
    busy: AtomicU64,
    crash: Mutex<Option<Box<dyn Any + Send>>>,
    owner: Thread,
    /// Abschnitt des Auftraggebers, nur für eine Aufnahme
    part: &'static str,
}
// `call` ist `Sync`, und `run` sorgt dafür, dass es noch lebt
unsafe impl Send for Job {}
unsafe impl Sync for Job {}

#[derive(Default)]
struct Pool {
    open: Mutex<Vec<Arc<Job>>>,
    wake: Condvar,
    /// Zählt neue Aufträge, damit wache Helfer nicht am Schloss zerren
    news: AtomicUsize,
}
static POOL: OnceLock<(Arc<Pool>, usize)> = OnceLock::new();
thread_local! {
    static ALONE: Cell<bool> = const { Cell::new(false) };
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}
fn pool() -> &'static (Arc<Pool>, usize) {
    POOL.get_or_init(|| {
        let all = std::thread::available_parallelism().map_or(1, |n| n.get());
        // Zwei Kerne bleiben für Treiber, Ton und Laden. Mehr als sieben Helfer brachten in keiner Szene etwas
        let own = std::env::var("SKALD_HANDS").ok().and_then(|v| v.parse().ok());
        let n = if alone() { 0 } else { own.unwrap_or(all.saturating_sub(2).min(7)) };
        let p = Arc::new(Pool::default());
        let made = (0..n).filter(|k| {
            let p = p.clone();
            std::thread::Builder::new().name(format!("hand {k}")).spawn(move || p.serve()).is_ok()
        });
        let made = made.count();
        (p, made)
    })
}
pub fn alone() -> bool {
    static ONLY: OnceLock<bool> = OnceLock::new();
    *ONLY.get_or_init(|| cfg!(target_family = "wasm") || std::env::var("SKALD_ALONE").is_ok_and(|v| v == "1"))
}
/// So viele Threads helfen mit
pub fn hands() -> usize {
    pool().1
}
/// Auf diesem Thread alles selbst rechnen: für Testspieler, von denen schon auf jedem Kern einer läuft
pub fn serial(on: bool) {
    ALONE.set(on);
}
/// Rechnet dieser Thread gerade alles selbst, weil neben ihm andere dasselbe tun?
pub fn is_serial() -> bool {
    ALONE.get()
}
/// `f(k)` für alle `k` unter `len`, je `grain` am Stück. Kehrt zurück, wenn alles gerechnet ist
pub fn each(len: usize, grain: usize, f: impl Fn(usize) + Sync) {
    let grain = grain.max(1);
    if len <= grain || ALONE.get() || hands() == 0 {
        return (0..len).for_each(f);
    }
    run(len, grain, &f);
}
/// Dasselbe für eine Liste, von der jedes Stück nur sein eigenes Ding anfasst
pub fn each_with<T: Send>(all: &mut [T], grain: usize, f: impl Fn(usize, &mut T) + Sync) {
    struct At<T>(*mut T);
    unsafe impl<T: Send> Sync for At<T> {}
    impl<T> At<T> {
        fn get(&self, k: usize) -> *mut T {
            unsafe { self.0.add(k) }
        }
    }
    let (at, len) = (At(all.as_mut_ptr()), all.len());
    // `each` gibt jede Nummer genau einmal aus, also hält niemand dasselbe Ding zweimal
    each(len, grain, |k| f(k, unsafe { &mut *at.get(k) }));
}
/// Beides gleichzeitig, `a` hier und `b` nebenan. Hat niemand Zeit, rechnet dieser Thread `b` danach
pub fn join<A, B: Send>(a: impl FnOnce() -> A, b: impl FnOnce() -> B + Send) -> (A, B) {
    if ALONE.get() || hands() == 0 {
        return (a(), b());
    }
    let (work, out) = (Mutex::new(Some(b)), Mutex::new(None));
    let call = |_: usize| {
        let b = lock(&work).take().expect("once");
        let r = b();
        *lock(&out) = Some(r);
    };
    let job = post(1, 1, &call);
    let done = Done(&job);
    let a = a();
    job.work();
    drop(done);
    job.settle();
    (a, lock(&out).take().expect("finished"))
}

fn run(len: usize, grain: usize, f: &(dyn Fn(usize) + Sync)) {
    let job = post(len, grain, f);
    let done = Done(&job);
    job.work();
    drop(done);
    job.settle();
}
fn post(len: usize, grain: usize, f: &(dyn Fn(usize) + Sync)) -> Arc<Job> {
    // Die Lebenszeit fällt hier weg. `Done` nimmt den Auftrag zurück und wartet, bevor `f` endet, auch bei einem Absturz
    let call = unsafe { std::mem::transmute::<*const (dyn Fn(usize) + Sync + '_), *const (dyn Fn(usize) + Sync)>(f) };
    let job = Arc::new(Job {
        call,
        len,
        grain,
        next: AtomicUsize::new(0),
        inside: AtomicUsize::new(0),
        busy: AtomicU64::new(0),
        crash: Mutex::new(None),
        owner: std::thread::current(),
        part: if lanes::on() { current().unwrap_or("work") } else { "work" },
    });
    let (p, hands) = pool();
    lock(&p.open).push(job.clone());
    p.news.fetch_add(1, Release);
    let pieces = len.div_ceil(grain);
    if pieces > *hands {
        p.wake.notify_all();
    } else {
        (1..pieces).for_each(|_| p.wake.notify_one());
    }
    job
}
/// Nimmt den Auftrag zurück und wartet auf alle, die noch daran sitzen
struct Done<'a>(&'a Arc<Job>);
impl Drop for Done<'_> {
    fn drop(&mut self) {
        // Nach dem Austragen kommt keiner mehr dazu
        lock(&pool().0.open).retain(|j| !Arc::ptr_eq(j, self.0));
        let t = Instant::now();
        while self.0.inside.load(Acquire) > 0 {
            if t.elapsed() < AWAKE {
                std::hint::spin_loop()
            } else {
                std::thread::park_timeout(Duration::from_millis(1))
            }
        }
        lanes::note_since("wait for helpers", t);
    }
}
impl Job {
    fn work(&self) {
        loop {
            let at = self.next.fetch_add(self.grain, Relaxed);
            if at >= self.len {
                return;
            }
            // Gültig: siehe `Done`
            let f = unsafe { &*self.call };
            (at..(at + self.grain).min(self.len)).for_each(f);
        }
    }
    fn settle(&self) {
        helped(self.busy.load(Relaxed));
        if let Some(p) = lock(&self.crash).take() {
            resume_unwind(p);
        }
    }
}
impl Pool {
    fn serve(&self) {
        loop {
            let job = self.next();
            let t = Clock::Wall.now();
            if let Err(p) = catch_unwind(AssertUnwindSafe(|| job.work())) {
                job.next.store(job.len, Relaxed);
                *lock(&job.crash) = Some(p);
            }
            let now = Clock::Wall.now();
            job.busy.fetch_add(now - t, Relaxed);
            lanes::note(job.part, t, now);
            let owner = job.owner.clone();
            if job.inside.fetch_sub(1, Release) == 1 {
                owner.unpark();
            }
        }
    }
    fn next(&self) -> Arc<Job> {
        loop {
            let news = self.news.load(Acquire);
            let open = lock(&self.open);
            if let Some(j) = Self::pick(&open) {
                return j;
            }
            drop(open);
            let t = Instant::now();
            while self.news.load(Acquire) == news && t.elapsed() < AWAKE {
                std::hint::spin_loop();
            }
            if self.news.load(Acquire) == news {
                let open = lock(&self.open);
                if self.news.load(Acquire) == news {
                    drop(self.wake.wait(open));
                }
            }
        }
    }
    /// Der älteste Auftrag, von dem noch etwas übrig ist. Wer ihn hat, steht darin, solange das Schloss zu ist
    fn pick(open: &[Arc<Job>]) -> Option<Arc<Job>> {
        let j = open.iter().find(|j| j.next.load(Relaxed) < j.len)?;
        j.inside.fetch_add(1, Acquire);
        Some(j.clone())
    }
}

#[cfg(test)]
#[path = "jobs_tests.rs"]
mod tests;
