use parking_lot::{Condvar, Mutex};

const CALM: usize = 4;

#[derive(Default)]
struct State {
    working: usize,
    calm: Option<usize>,
    ended: bool,
    left: Vec<&'static str>,
    threads: Vec<Thread>,
}
#[derive(Default)]
pub struct Crew {
    state: Mutex<State>,
    news: Condvar,
}
pub(crate) struct Turn<'a>(&'a Crew, u32, usize);
impl Drop for Turn<'_> {
    fn drop(&mut self) {
        let mut s = self.0.state.lock();
        s.working -= self.2;
        s.threads.retain(|t| t.id != self.1);
        Thread::here().hurry(true);
        self.0.news.notify_one();
    }
}

pub(super) fn calm(cores: usize) -> usize {
    (cores / 2).clamp(1, CALM)
}
impl Crew {
    pub fn calm(cores: usize) -> Self {
        Self { state: Mutex::new(State { calm: Some(calm(cores)), ..State::default() }), news: Condvar::new() }
    }
    pub fn hands(&self, all: usize) -> usize {
        self.state.lock().calm.unwrap_or(all).min(all)
    }
    pub fn hurry(&self) {
        let mut s = self.state.lock();
        if s.calm.take().is_some() {
            crate::LOAD.hands(rayon::current_num_threads());
            s.threads.iter().for_each(|t| t.hurry(true));
            self.news.notify_all();
        }
    }
    pub fn end(&self) {
        self.state.lock().ended = true;
        self.news.notify_all();
    }
    pub fn left(&self) -> Vec<&'static str> {
        self.state.lock().left.clone()
    }
    pub(super) fn expect(&self, all: impl Iterator<Item = &'static str>) {
        self.state.lock().left = all.collect();
    }
    pub(super) fn done(&self, name: &str) {
        let left = &mut self.state.lock().left;
        left.iter().position(|n| *n == name).map(|i| left.remove(i));
    }
    pub(super) fn is_ended(&self) -> bool {
        self.state.lock().ended
    }
    pub(super) fn turn(&self) -> Option<Turn<'_>> {
        let mut s = self.state.lock();
        while !s.ended && s.calm.is_some_and(|most| s.working >= most) {
            self.news.wait(&mut s);
        }
        if s.ended {
            return None;
        }
        Some(self.enter(&mut s, 1))
    }
    pub(crate) fn join_in(&self) -> Option<Turn<'_>> {
        let mut s = self.state.lock();
        (!s.ended).then(|| self.enter(&mut s, 0))
    }
    fn enter(&self, s: &mut State, counts: usize) -> Turn<'_> {
        s.working += counts;
        let t = Thread::here();
        t.hurry(s.calm.is_none());
        let id = t.id;
        s.threads.push(t);
        Turn(self, id, counts)
    }
}

pub fn humble() {
    Thread::here().hurry(false);
}

#[cfg(windows)]
mod os {
    use std::ffi::c_void;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThreadId() -> u32;
        fn OpenThread(access: u32, inherit: i32, id: u32) -> *mut c_void;
        fn SetThreadPriority(thread: *mut c_void, priority: i32) -> i32;
        fn CloseHandle(thread: *mut c_void) -> i32;
    }
    const SET_INFORMATION: u32 = 0x20;
    const LOWEST: i32 = -2;

    pub struct Thread {
        pub id: u32,
        handle: *mut c_void,
    }
    unsafe impl Send for Thread {}
    impl Thread {
        pub fn here() -> Self {
            let id = unsafe { GetCurrentThreadId() };
            Self { id, handle: unsafe { OpenThread(SET_INFORMATION, 0, id) } }
        }
        pub fn hurry(&self, on: bool) {
            if !self.handle.is_null() {
                unsafe { SetThreadPriority(self.handle, if on { 0 } else { LOWEST }) };
            }
        }
    }
    impl Drop for Thread {
        fn drop(&mut self) {
            if !self.handle.is_null() {
                unsafe { CloseHandle(self.handle) };
            }
        }
    }
}
#[cfg(not(windows))]
mod os {
    use std::sync::atomic::{AtomicU32, Ordering};

    static NEXT: AtomicU32 = AtomicU32::new(0);
    thread_local!(static ID: u32 = NEXT.fetch_add(1, Ordering::Relaxed));

    pub struct Thread {
        pub id: u32,
    }
    impl Thread {
        pub fn here() -> Self {
            Self { id: ID.with(|id| *id) }
        }
        pub fn hurry(&self, _: bool) {}
    }
}
use os::Thread;

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        sync::atomic::{AtomicUsize, Ordering},
        thread::{scope, sleep},
        time::{Duration, Instant},
    };

    #[test]
    fn a_calm_crew_never_takes_more_than_half_of_the_cores() {
        assert_eq!([1, 2, 3, 4, 6, 8, 16, 64].map(calm), [1, 1, 1, 2, 3, 4, 4, 4]);
        assert_eq!((Crew::calm(12).hands(12), Crew::calm(12).hands(2), Crew::default().hands(12)), (4, 2, 12));
    }
    #[test]
    fn a_crew_tells_what_is_left() {
        let crew = Crew::calm(4);
        assert!(crew.left().is_empty());
        crew.expect(["lighting", "vs", "vs"].into_iter());
        crew.done("vs");
        crew.done("nobody");
        assert_eq!(crew.left(), ["lighting", "vs"]);
    }
    #[test]
    fn the_others_join_in_as_soon_as_somebody_waits() {
        let (crew, now) = (Crew::calm(4), AtomicUsize::new(0));
        let until = |n: usize| {
            let end = Instant::now() + Duration::from_secs(30);
            while now.load(Ordering::SeqCst) != n {
                assert!(Instant::now() < end, "{} instead of {n}", now.load(Ordering::SeqCst));
                sleep(Duration::from_millis(1));
            }
        };
        let gate = Mutex::new(());
        scope(|s| {
            let held = gate.lock();
            let work = || {
                while let Some(_turn) = crew.turn() {
                    now.fetch_add(1, Ordering::SeqCst);
                    drop(gate.lock());
                    now.fetch_sub(1, Ordering::SeqCst);
                }
            };
            (0..6).for_each(|_| drop(s.spawn(work)));
            until(2);
            sleep(Duration::from_millis(20));
            until(2);
            crew.hurry();
            until(6);
            crew.end();
            drop(held);
        });
        assert!(crew.turn().is_none() && now.load(Ordering::SeqCst) == 0);
    }
}
