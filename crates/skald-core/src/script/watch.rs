use mlua::{Function, Lua, VmState, luau::InterruptHandle};
use skald_work::{Instant, alone};
use std::{
    cell::Cell,
    collections::HashMap,
    sync::{
        Arc, LazyLock, Mutex, MutexGuard, PoisonError, Weak,
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
    },
    thread::Thread,
    time::Duration,
};

const LIMIT: u32 = 3000;
const BEAT: Duration = Duration::from_millis(1);
const LOOK: u32 = 1024;
const AGAIN: u32 = 100;

type Place = (&'static str, &'static str);
#[derive(Default)]
struct Inner {
    on: AtomicBool,
    hits: AtomicU32,
    handle: Mutex<Option<InterruptHandle>>,
    since: Mutex<Option<Instant>>,
    next: AtomicU32,
    seen: Mutex<HashMap<Place, u32>>,
    listens: AtomicBool,
    fresh: Mutex<Vec<(Place, u32)>>,
}
#[derive(Clone, Debug)]
pub struct Hot {
    pub at: &'static str,
    pub function: &'static str,
    pub share: f32,
}
#[derive(Clone)]
pub struct Watch(Arc<Inner>);
pub(super) struct Pulse(Weak<Inner>);
impl Pulse {
    pub(super) fn calm(&self) {
        if let Some(i) = self.0.upgrade() {
            i.hits.store(0, Relaxed);
            i.next.store(0, Relaxed);
        }
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn look(state: Weak<Inner>) -> impl Fn(&Lua) -> mlua::Result<VmState> {
    let calls = Cell::new(0u32);
    move |lua| {
        calls.set(calls.get().wrapping_add(1));
        if !calls.get().is_multiple_of(LOOK) {
            return Ok(VmState::Continue);
        }
        state.upgrade().map_or(Ok(VmState::Continue), |s| s.look(lua))
    }
}

impl Watch {
    pub fn new(lua: &Lua) -> Self {
        let me = Arc::new(Inner::default());
        let state = Arc::downgrade(&me);
        let answer = move |lua: &Lua| match state.upgrade() {
            Some(s) => s.answer(lua),
            None => Ok(VmState::Continue),
        };
        if alone() {
            lua.set_interrupt(look(Arc::downgrade(&me)));
        } else {
            *lock(&me.handle) = Some(lua.set_interrupt_oneshot(answer));
            lock(&KNOCKER.all).push(Arc::downgrade(&me));
        }
        lua.set_app_data(Pulse(Arc::downgrade(&me)));
        Self(me)
    }
    pub fn late(&self, lua: &Lua) -> mlua::Result<Function> {
        let state = Arc::downgrade(&self.0);
        lua.create_function(move |_, ()| Ok(state.upgrade().is_some_and(|s| s.hits.load(Relaxed) > LIMIT)))
    }
    pub fn call(&self) -> Call<'_> {
        self.fresh();
        Call(&self.0)
    }
    pub(super) fn fresh(&self) {
        self.0.hits.store(0, Relaxed);
        self.0.next.store(0, Relaxed);
        self.0.on.store(true, Relaxed);
        if alone() {
            *lock(&self.0.since) = Some(Instant::now());
        } else {
            KNOCKER.wake();
        }
    }
    pub fn hot(&self) -> (Vec<Hot>, u32) {
        let seen = lock(&self.0.seen);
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
    pub fn listen(&self, on: bool) {
        self.0.listens.store(on, Relaxed);
    }
    pub fn heard(&self, out: &mut Vec<Hot>) {
        let mut all = lock(&self.0.fresh);
        let sum: u32 = all.iter().map(|(_, n)| *n).sum();
        out.extend(all.drain(..).map(|(p, n)| Hot { at: p.0, function: p.1, share: n as f32 / sum as f32 }));
    }
}
pub struct Call<'a>(&'a Inner);
impl Drop for Call<'_> {
    fn drop(&mut self) {
        self.0.on.store(false, Relaxed);
        lock(&self.0.handle).iter().for_each(InterruptHandle::disarm);
    }
}
impl Inner {
    fn look(&self, lua: &Lua) -> mlua::Result<VmState> {
        let now = Instant::now();
        let mut since = lock(&self.since);
        let ms = since.map_or(0, |t| (now - t).as_millis()).min(LOOK as u128) as u32;
        if ms == 0 {
            return Ok(VmState::Continue);
        }
        *since = Some(now);
        drop(since);
        self.hits.fetch_add(ms - 1, Relaxed);
        self.answer(lua)
    }
    fn answer(&self, lua: &Lua) -> mlua::Result<VmState> {
        let hits = self.hits.fetch_add(1, Relaxed);
        if hits > LIMIT && hits >= self.next.load(Relaxed) {
            self.next.store(hits + AGAIN, Relaxed);
            return Err(mlua::Error::runtime(
                "the script runs for more than 3 s: probably an endless loop without wait()",
            ));
        }
        let place = lua.inspect_stack(0, |d| {
            #[cfg(not(target_family = "wasm"))]
            super::hot::feel(lua, d);
            let (s, line) = (d.source(), d.current_line().unwrap_or(0));
            let file = s.short_src.unwrap_or_default();
            let name = d.names().name.map(|n| skald_work::name(&n));
            (skald_work::name(&format!("{file}:{line}")), name.unwrap_or("(top level or nameless)"))
        });
        if let Some(p) = place {
            *lock(&self.seen).entry(p).or_default() += 1;
            if self.listens.load(Relaxed) && !p.0.starts_with("bots/") {
                let mut fresh = lock(&self.fresh);
                match fresh.iter_mut().find(|f| f.0 == p) {
                    Some(f) => f.1 += 1,
                    None => fresh.push((p, 1)),
                }
            }
        }
        Ok(VmState::Continue)
    }
}

struct Knocker {
    all: Mutex<Vec<Weak<Inner>>>,
    asleep: AtomicBool,
    thread: Mutex<Option<Thread>>,
}
static KNOCKER: LazyLock<Knocker> = LazyLock::new(|| {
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
                std::thread::park_timeout(Duration::from_millis(200));
                self.asleep.store(false, Relaxed);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_script_that_ran_too_long_leaves_time_to_put_the_rest_in_order() {
        let (lua, w) = (Lua::new(), Inner::default());
        assert!(w.answer(&lua).is_ok());
        w.hits.store(LIMIT + 1, Relaxed);
        assert!(w.answer(&lua).is_err());
        assert!((1..AGAIN).all(|_| w.answer(&lua).is_ok()));
        assert!(w.answer(&lua).is_err());
    }
}
