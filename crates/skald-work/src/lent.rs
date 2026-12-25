//! Ein Ding, das für eine Weile einem anderen Thread gehört.
use crate::{alone, part};
use std::{
    any::Any,
    ops::{Deref, DerefMut},
    panic::{AssertUnwindSafe, catch_unwind, resume_unwind},
    sync::{
        Arc, Condvar, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering::*},
    },
};

type Job = Box<dyn FnOnce() + Send>;
#[derive(Default)]
struct State {
    job: Option<Job>,
    end: bool,
    crash: Option<Box<dyn Any + Send>>,
}
#[derive(Default)]
struct Line {
    state: Mutex<State>,
    news: Condvar,
    /// Der andere Thread hat es gerade
    out: AtomicBool,
}
impl Line {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
    fn wait_for<'a>(&'a self, s: MutexGuard<'a, State>) -> MutexGuard<'a, State> {
        self.news.wait(s).unwrap_or_else(PoisonError::into_inner)
    }
    fn serve(&self) {
        loop {
            let mut s = self.lock();
            let job = loop {
                match s.job.take() {
                    Some(j) => break j,
                    None if s.end => return,
                    None => s = self.wait_for(s),
                }
            };
            drop(s);
            let r = catch_unwind(AssertUnwindSafe(job));
            let mut s = self.lock();
            s.crash = r.err();
            self.out.store(false, Release);
            drop(s);
            self.news.notify_all();
        }
    }
}
/// Wer es anfasst, während es verliehen ist, wartet, bis es zurück ist. So kann niemand vergessen, zu warten.
/// Ohne [`Self::lend`] nur ein Kasten um `T`
pub struct Lent<T: Send + 'static> {
    /// Aus einem `Box`, und das bleibt es auch
    thing: *mut T,
    line: Arc<Line>,
    hand: Option<std::thread::JoinHandle<()>>,
}
// Es gehört immer nur einem Thread, und Verweise darauf gibt es erst, wenn es zurück ist
unsafe impl<T: Send> Send for Lent<T> {}
unsafe impl<T: Send + Sync> Sync for Lent<T> {}

struct Way<T>(*mut T);
unsafe impl<T: Send> Send for Way<T> {}
impl<T> Way<T> {
    fn there(self) -> *mut T {
        self.0
    }
}
impl<T: Send + 'static> Lent<T> {
    pub fn new(thing: T) -> Self {
        Self { thing: Box::into_raw(Box::new(thing)), line: Default::default(), hand: None }
    }
    /// `f` rechnet auf dem anderen Thread, dieser macht weiter
    pub fn lend(&mut self, f: impl FnOnce(&mut T) + Send + 'static) {
        self.wait();
        if self.hand.is_none() && !alone() {
            let line = self.line.clone();
            let b = std::thread::Builder::new().name("picture".into()).stack_size(8 << 20);
            self.hand = b.spawn(move || line.serve()).ok();
        }
        if self.hand.is_none() {
            return f(self);
        }
        let way = Way(self.thing);
        // Gültig: `wait` steht vor jedem anderen Zugriff und vor dem Ende
        let job: Job = Box::new(move || f(unsafe { &mut *way.there() }));
        self.line.out.store(true, Release);
        self.line.lock().job = Some(job);
        self.line.news.notify_all();
    }
    /// Ist es gerade verliehen?
    pub fn away(&self) -> bool {
        self.line.out.load(Acquire)
    }
    /// Warten, bis es zurück ist. Ein Absturz drüben geht hier weiter
    pub fn wait(&self) {
        if self.away() {
            part!("wait for the picture");
            let mut s = self.line.lock();
            while self.away() {
                s = self.line.wait_for(s);
            }
        }
        if self.hand.is_some()
            && let Some(p) = self.line.lock().crash.take()
        {
            resume_unwind(p);
        }
    }
}
impl<T: Send + 'static> Deref for Lent<T> {
    type Target = T;
    fn deref(&self) -> &T {
        if self.hand.is_some() {
            self.wait();
        }
        unsafe { &*self.thing }
    }
}
impl<T: Send + 'static> DerefMut for Lent<T> {
    fn deref_mut(&mut self) -> &mut T {
        if self.hand.is_some() {
            self.wait();
        }
        unsafe { &mut *self.thing }
    }
}
impl<T: Send + 'static> Drop for Lent<T> {
    fn drop(&mut self) {
        self.line.lock().end = true;
        self.line.news.notify_all();
        // Der Auftrag davor geht noch zu Ende
        self.hand.take().into_iter().for_each(|h| drop(h.join()));
        drop(unsafe { Box::from_raw(self.thing) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    #[test]
    fn whoever_touches_it_waits() {
        let mut v = Lent::new(vec![1]);
        for k in 0..50 {
            v.lend(move |v| {
                std::thread::sleep(Duration::from_micros(300));
                v.push(k);
            });
            assert_eq!(v.len(), k as usize + 2);
            assert!(!v.away());
        }
        v.lend(|v| v.clear());
        v.push(5);
        assert_eq!(*v, [5]);
    }
    #[test]
    fn a_crash_comes_back_and_the_end_waits() {
        let mut v = Lent::new(0u32);
        v.lend(|_| panic!("over there"));
        assert!(catch_unwind(AssertUnwindSafe(|| *v)).is_err());
        let done = Arc::new(AtomicBool::new(false));
        let d = done.clone();
        v.lend(move |v| {
            std::thread::sleep(Duration::from_millis(5));
            *v += 1;
            d.store(true, Release);
        });
        drop(v);
        assert!(done.load(Acquire));
    }
}
