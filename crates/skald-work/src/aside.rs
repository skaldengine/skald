use crate::{Instant, alone};
use std::{
    cell::RefCell,
    collections::VecDeque,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    thread::{Builder, JoinHandle},
    time::Duration,
};

const STACK: usize = 8 << 20;

type Work = Box<dyn FnOnce() + Send>;
struct Errand(Mutex<Option<Work>>);
type Out<T> = Arc<Mutex<Option<std::thread::Result<T>>>>;

thread_local! {
    static WAITING: RefCell<VecDeque<Arc<Errand>>> = const { RefCell::new(VecDeque::new()) };
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}
impl Errand {
    fn run(&self) {
        let mut work = lock(&self.0);
        if let Some(w) = work.take() {
            w();
        }
    }
}

pub struct Aside<T> {
    errand: Arc<Errand>,
    out: Out<T>,
    thread: Option<JoinHandle<()>>,
}
pub fn aside<T: Send + 'static>(name: &str, work: impl FnOnce() -> T + Send + 'static) -> Aside<T> {
    start(name, alone(), work)
}
fn start<T: Send + 'static>(name: &str, alone: bool, work: impl FnOnce() -> T + Send + 'static) -> Aside<T> {
    let out = Out::<T>::default();
    let told = out.clone();
    let work: Work = Box::new(move || {
        let r = catch_unwind(AssertUnwindSafe(work));
        *lock(&told) = Some(r);
    });
    let errand = Arc::new(Errand(Mutex::new(Some(work))));
    if alone {
        if WAITING.try_with(|w| w.borrow_mut().push_back(errand.clone())).is_err() {
            errand.run();
        }
        return Aside { errand, out, thread: None };
    }
    let there = errand.clone();
    let thread = Builder::new().name(name.into()).stack_size(STACK).spawn(move || there.run()).ok();
    if thread.is_none() {
        errand.run();
    }
    Aside { errand, out, thread }
}
impl<T> Aside<T> {
    pub fn is_finished(&self) -> bool {
        lock(&self.out).is_some()
    }
    pub fn join(self) -> std::thread::Result<T> {
        let Self { errand, out, thread } = self;
        if let Some(t) = thread {
            t.join()?;
        } else {
            let _ = WAITING.try_with(|w| w.borrow_mut().retain(|e| !Arc::ptr_eq(e, &errand)));
            errand.run();
        }
        let r = lock(&out).take();
        r.unwrap_or_else(|| Err(Box::new("the work beside the game never ended")))
    }
}
pub fn spare(limit: Duration) -> bool {
    let begun = Instant::now();
    while let Some(e) = WAITING.with_borrow_mut(VecDeque::pop_front) {
        e.run();
        if begun.elapsed() >= limit {
            break;
        }
    }
    WAITING.with_borrow(|w| !w.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        sync::atomic::{AtomicU32, Ordering::*},
        thread::{current, sleep},
    };
    #[test]
    fn work_runs_on_a_thread_of_its_own() {
        let me = current().id();
        let a = start("elsewhere", false, move || (current().id() != me, current().name() == Some("elsewhere")));
        assert_eq!(a.join().unwrap(), (true, true));
        let a = start("soon", false, || 7);
        while !a.is_finished() {
            sleep(Duration::from_millis(1));
        }
        assert_eq!(a.join().unwrap(), 7);
    }
    #[test]
    fn alone_the_work_waits_until_somebody_needs_it() {
        let ran = Arc::new(AtomicU32::new(0));
        let add = |n: u32| {
            let ran = ran.clone();
            start("later", true, move || ran.fetch_add(n, Relaxed))
        };
        let (a, b) = (add(1), add(10));
        assert!(!a.is_finished() && ran.load(Relaxed) == 0);
        assert_eq!(b.join().unwrap(), 0);
        assert!(!a.is_finished() && ran.load(Relaxed) == 10);
        assert!(!spare(Duration::from_secs(1)));
        assert!(a.is_finished());
        assert_eq!((a.join().unwrap(), ran.load(Relaxed)), (10, 11));
    }
    #[test]
    fn spare_time_ends_and_nothing_gets_lost() {
        let ran = Arc::new(AtomicU32::new(0));
        for _ in 0..3 {
            let ran = ran.clone();
            drop(start("dropped", true, move || {
                sleep(Duration::from_millis(3));
                ran.fetch_add(1, Relaxed);
            }));
        }
        assert!(spare(Duration::from_millis(1)));
        assert_eq!(ran.load(Relaxed), 1);
        assert!(!spare(Duration::from_secs(9)));
        assert_eq!(ran.load(Relaxed), 3);
    }
    #[test]
    fn work_may_start_more_work() {
        let a = start("outer", true, || start("inner", true, || 5).join().unwrap() + 1);
        assert_eq!(a.join().unwrap(), 6);
        drop(start("outer", true, || drop(start("inner", true, || ()))));
        assert!(spare(Duration::ZERO));
        assert!(!spare(Duration::ZERO));
    }
    #[test]
    fn a_crash_is_told_to_whoever_joins() {
        for alone in [false, true] {
            assert!(start("crash", alone, || -> () { panic!("beside the game") }).join().is_err());
        }
    }
    #[test]
    fn another_thread_can_join_what_waits_here() {
        let a = start("handed over", true, || 3);
        assert_eq!(std::thread::spawn(move || a.join().unwrap()).join().unwrap(), 3);
        assert!(!spare(Duration::ZERO));
    }
}
