//! Aufpasser für laufende Skripte. Ein Thread klopft jede Millisekunde an, das Skript antwortet an der nächsten sicheren
//! Stelle. Aus den Antworten folgt zweierlei: Wer zu oft antwortet, ohne fertig zu werden, steckt in einer
//! Endlosschleife, und wo er am häufigsten antwortet, bleibt die Zeit. Zwischen zwei Klopfern kostet das nichts.
use mlua::{Function, Lua, VmState, luau::InterruptHandle};
use std::{
    collections::HashMap,
    sync::{
        Arc, LazyLock, Mutex, MutexGuard, PoisonError, Weak,
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
    },
    thread::Thread,
    time::Duration,
};

/// So viele ms darf ein Aufruf im Skript rechnen. Lädt es etwas oder ist der PC voll, antwortet es nicht, das zählt nicht
const LIMIT: u32 = 3000;
const BEAT: Duration = Duration::from_millis(1);

/// Stelle im Text und Name der Funktion
type Place = (&'static str, &'static str);
#[derive(Default)]
struct Inner {
    /// Läuft gerade Luau?
    on: AtomicBool,
    /// Antworten im laufenden Aufruf
    hits: AtomicU32,
    handle: Mutex<Option<InterruptHandle>>,
    seen: Mutex<HashMap<Place, u32>>,
}
/// Eine Zeile, an der ein Skript Zeit verbrachte
#[derive(Clone, Debug)]
pub struct Hot {
    /// `scripts/yard.luau:212`
    pub at: &'static str,
    pub function: &'static str,
    /// Anteil an der Zeit aller Skripte
    pub share: f32,
}
pub struct Watch(Arc<Inner>);
pub(super) struct Pulse(Weak<Inner>);
impl Pulse {
    pub(super) fn calm(&self) {
        self.0.upgrade().iter().for_each(|i| i.hits.store(0, Relaxed));
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Watch {
    pub fn new(lua: &Lua) -> Self {
        let me = Arc::new(Inner::default());
        let state = Arc::downgrade(&me);
        let handle = lua.set_interrupt_oneshot(move |lua| match state.upgrade() {
            Some(s) => s.answer(lua),
            None => Ok(VmState::Continue),
        });
        *lock(&me.handle) = Some(handle);
        lua.set_app_data(Pulse(Arc::downgrade(&me)));
        lock(&KNOCKER.all).push(Arc::downgrade(&me));
        Self(me)
    }
    pub fn late(&self, lua: &Lua) -> mlua::Result<Function> {
        let state = Arc::downgrade(&self.0);
        lua.create_function(move |_, ()| Ok(state.upgrade().is_some_and(|s| s.hits.load(Relaxed) > LIMIT)))
    }
    /// Beginn eines Aufrufs. Er endet mit dem Wert
    pub fn call(&self) -> Call<'_> {
        self.0.hits.store(0, Relaxed);
        self.0.on.store(true, Relaxed);
        KNOCKER.wake();
        Call(&self.0)
    }
    /// Wo die Zeit seit `reset` blieb, das Teuerste zuerst, und aus wie vielen Antworten das folgt
    pub fn hot(&self) -> (Vec<Hot>, u32) {
        let seen = lock(&self.0.seen);
        // Der Testspieler gehört nicht zum Spiel
        let all: Vec<_> = seen.iter().filter(|(p, _)| !p.0.starts_with("bots/")).collect();
        let sum: u32 = all.iter().map(|(_, n)| **n).sum();
        let hot = |(p, n): (&Place, &u32)| Hot { at: p.0, function: p.1, share: *n as f32 / sum.max(1) as f32 };
        let mut v: Vec<Hot> = all.into_iter().map(hot).collect();
        v.sort_by(|a, b| b.share.total_cmp(&a.share).then(a.at.cmp(b.at)));
        (v, sum)
    }
    pub fn reset(&self) {
        lock(&self.0.seen).clear();
    }
}
pub struct Call<'a>(&'a Inner);
impl Drop for Call<'_> {
    fn drop(&mut self) {
        self.0.on.store(false, Relaxed);
        // Ein Klopfer von eben gilt nicht dem nächsten Aufruf
        lock(&self.0.handle).iter().for_each(InterruptHandle::disarm);
    }
}
impl Inner {
    fn answer(&self, lua: &Lua) -> mlua::Result<VmState> {
        if self.hits.fetch_add(1, Relaxed) > LIMIT {
            // Fängt das Skript den Fehler mit pcall, kommt er beim nächsten Klopfen wieder
            return Err(mlua::Error::runtime(
                "the script runs for more than 3 s: probably an endless loop without wait()",
            ));
        }
        let place = lua.inspect_stack(0, |d| {
            let (s, line) = (d.source(), d.current_line().unwrap_or(0));
            let file = s.short_src.unwrap_or_default();
            let name = d.names().name.map(|n| skald_work::name(&n));
            (skald_work::name(&format!("{file}:{line}")), name.unwrap_or("(top level or nameless)"))
        });
        if let Some(p) = place {
            *lock(&self.seen).entry(p).or_default() += 1;
        }
        Ok(VmState::Continue)
    }
}

/// Der Thread, der klopft. Ruht, solange kein Skript läuft
struct Knocker {
    all: Mutex<Vec<Weak<Inner>>>,
    asleep: AtomicBool,
    thread: Mutex<Option<Thread>>,
}
static KNOCKER: LazyLock<Knocker> = LazyLock::new(|| {
    // Ohne diesen Thread fehlen nur Messung und Schutz
    let _ = std::thread::Builder::new().name("script watch".into()).spawn(|| KNOCKER.run());
    Knocker { all: Mutex::default(), asleep: AtomicBool::new(false), thread: Mutex::default() }
});
impl Knocker {
    fn wake(&self) {
        if self.asleep.load(Relaxed) && self.asleep.swap(false, Relaxed) {
            lock(&self.thread).iter().for_each(Thread::unpark);
        }
    }
    fn run(&self) {
        *lock(&self.thread) = Some(std::thread::current());
        let mut idle = 0;
        loop {
            std::thread::sleep(BEAT);
            let mut any = false;
            lock(&self.all).retain(|w| {
                let Some(s) = w.upgrade() else { return false };
                if s.on.load(Relaxed) {
                    any = true;
                    lock(&s.handle).iter().for_each(|h| _ = h.arm());
                }
                true
            });
            idle = if any { 0 } else { idle + 1 };
            if idle > 500 {
                self.asleep.store(true, Relaxed);
                // Verpasst er das Wecken um Haaresbreite, wacht er bald von selbst auf
                std::thread::park_timeout(Duration::from_millis(200));
                self.asleep.store(false, Relaxed);
            }
        }
    }
}
