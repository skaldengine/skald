use anyhow::Result;
use rayon::{ThreadPool, ThreadPoolBuilder};
use std::{
    cell::Cell,
    panic::resume_unwind,
    sync::{
        Condvar, Mutex, MutexGuard, OnceLock, PoisonError,
        atomic::{AtomicUsize, Ordering::Relaxed},
    },
    thread::{JoinHandle, available_parallelism, scope},
};

const LIMIT: u64 = 2500 << 20;

static USED: Mutex<u64> = Mutex::new(0);
static LESS: Condvar = Condvar::new();

fn used() -> MutexGuard<'static, u64> {
    USED.lock().unwrap_or_else(PoisonError::into_inner)
}
struct Room(u64);
impl Drop for Room {
    fn drop(&mut self) {
        *used() -= self.0;
        LESS.notify_all();
    }
}
fn room(bytes: u64) -> Room {
    let full = |u: &mut u64| *u > 0 && *u + bytes > LIMIT;
    let mut u = LESS.wait_while(used(), full).unwrap_or_else(PoisonError::into_inner);
    *u += bytes;
    Room(bytes)
}
pub fn humble() {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetCurrentThread() -> *mut std::ffi::c_void;
            fn SetThreadPriority(thread: *mut std::ffi::c_void, priority: i32) -> i32;
        }
        unsafe { SetThreadPriority(GetCurrentThread(), -1) };
    }
}
#[cfg(windows)]
pub fn give_way<T>(thread: &JoinHandle<T>, on: bool) {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetThreadPriority(thread: *mut std::ffi::c_void, priority: i32) -> i32;
    }
    unsafe { SetThreadPriority(std::os::windows::io::AsRawHandle::as_raw_handle(thread), -(on as i32)) };
}
#[cfg(not(windows))]
pub fn give_way<T>(_: &JoinHandle<T>, _: bool) {}
#[cfg(windows)]
pub fn gives_way<T>(thread: &JoinHandle<T>) -> Option<bool> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetThreadPriority(thread: *mut std::ffi::c_void) -> i32;
    }
    Some(unsafe { GetThreadPriority(std::os::windows::io::AsRawHandle::as_raw_handle(thread)) } < 0)
}
#[cfg(not(windows))]
pub fn gives_way<T>(_: &JoinHandle<T>) -> Option<bool> {
    None
}
thread_local! {
    static QUIET: Cell<bool> = const { Cell::new(false) };
    static INSIDE: Cell<bool> = const { Cell::new(false) };
}
pub fn quietly<T>(on: bool, f: impl FnOnce() -> T) -> T {
    struct Back(bool);
    impl Drop for Back {
        fn drop(&mut self) {
            QUIET.set(self.0);
        }
    }
    let _back = Back(QUIET.replace(on));
    f()
}
fn hands(quiet: bool) -> Option<&'static ThreadPool> {
    static HANDS: [OnceLock<Option<ThreadPool>>; 2] = [const { OnceLock::new() }; 2];
    let build = || {
        let n = rayon::current_num_threads();
        let (n, name) = if quiet { (n.div_ceil(2), "cook aside") } else { (n, "cook") };
        let begin = move |_: usize| {
            INSIDE.set(true);
            if quiet {
                humble();
            }
        };
        let b = ThreadPoolBuilder::new().num_threads(n).thread_name(move |i| format!("{name} {i}"));
        b.start_handler(begin).build().ok()
    };
    HANDS[quiet as usize].get_or_init(build).as_ref()
}
pub fn with_room<T: Send>(bytes: u64, f: impl FnOnce() -> T + Send) -> T {
    if INSIDE.get() {
        *used() += bytes;
        let _more = Room(bytes);
        return f();
    }
    let _room = room(bytes);
    away(hands(QUIET.get()), f)
}
fn away<T: Send>(hands: Option<&ThreadPool>, f: impl FnOnce() -> T + Send) -> T {
    if hands.is_none() && cfg!(target_family = "wasm") {
        return f();
    }
    let work = || match hands {
        Some(h) => h.install(f),
        None => by_itself(f),
    };
    scope(|s| s.spawn(work).join()).unwrap_or_else(|p| resume_unwind(p))
}
fn by_itself<T: Send>(f: impl FnOnce() -> T + Send) -> T {
    INSIDE.set(true);
    match ThreadPoolBuilder::new().num_threads(1).use_current_thread().build() {
        Ok(one) => one.install(f),
        Err(_) => f(),
    }
}
pub fn apart<T: Sync, R: Send>(all: &[T], f: impl Fn(&T) -> Result<R> + Sync) -> Result<Vec<R>> {
    let n = available_parallelism().map_or(1, |n| n.get()).min(all.len());
    if n <= 1 {
        return all.iter().map(f).collect();
    }
    let next = AtomicUsize::new(0);
    let work = || {
        let mut out = vec![];
        while let Some((k, x)) = Some(next.fetch_add(1, Relaxed)).and_then(|k| Some((k, all.get(k)?))) {
            let r = f(x);
            if r.is_err() {
                next.store(all.len(), Relaxed);
            }
            out.push((k, r));
        }
        out
    };
    let mut done: Vec<_> = scope(|s| {
        let hands: Vec<_> = (0..n).map(|_| s.spawn(work)).collect();
        hands.into_iter().flat_map(|h| h.join().unwrap_or_else(|p| resume_unwind(p))).collect()
    });
    done.sort_unstable_by_key(|d| d.0);
    done.into_iter().map(|d| d.1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rayon::prelude::*;
    use std::{
        panic::catch_unwind,
        sync::{
            atomic::{AtomicU64, Ordering::SeqCst},
            mpsc::{RecvTimeoutError::Timeout, channel},
        },
        time::Duration,
    };
    fn ends<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
        let (send, done) = channel();
        std::thread::spawn(move || send.send(f()));
        loop {
            let before = STEPS.load(SeqCst);
            match done.recv_timeout(Duration::from_secs(120)) {
                Ok(t) => return t,
                Err(e) => assert!(e == Timeout && STEPS.load(SeqCst) > before, "stuck or crashed: {e}"),
            }
        }
    }
    static STEPS: AtomicU64 = AtomicU64::new(0);
    fn parts(k: u64) -> u64 {
        STEPS.fetch_add(1, SeqCst);
        (0..500u64).into_par_iter().map(|i| i % k).sum()
    }
    #[test]
    fn many_large_things_with_inner_work_finish_in_order() {
        let all: Vec<u64> = (0..60).collect();
        let one = |k: &u64| {
            let most = with_room(LIMIT / 2, || (0..20_000u64).into_par_iter().map(|x| x ^ k).max());
            assert!(most > Some(0));
            Ok(*k)
        };
        assert_eq!(apart(&all, one).unwrap(), all);
        let bad = |k: &u64| if *k == 7 { anyhow::bail!("seven") } else { Ok(*k) };
        assert_eq!(apart(&all, bad).unwrap_err().to_string(), "seven");
    }
    #[test]
    fn never_more_than_allowed_and_never_stuck() {
        let (now, most) = (AtomicU64::new(0), AtomicU64::new(0));
        std::thread::scope(|s| {
            for k in 0..24u64 {
                let (now, most) = (&now, &most);
                let bytes = if k == 23 { LIMIT * 2 } else { LIMIT / 3 };
                s.spawn(move || {
                    let _r = room(bytes);
                    let sum = now.fetch_add(bytes, SeqCst) + bytes;
                    assert!(sum <= LIMIT || sum == bytes, "{sum}");
                    most.fetch_max(sum, SeqCst);
                    std::thread::sleep(std::time::Duration::from_millis(2));
                    now.fetch_sub(bytes, SeqCst);
                });
            }
        });
        assert_eq!((now.load(SeqCst), most.load(SeqCst)), (0, LIMIT * 2));
    }
    #[test]
    fn quiet_work_has_threads_of_its_own_and_ends_with_its_block() {
        let name = || with_room(1, || std::thread::current().name().unwrap_or_default().to_string());
        assert!(quietly(true, name).starts_with("cook aside "));
        assert!(!name().contains("aside"));
        assert!(!quietly(true, || quietly(false, name)).contains("aside"));
    }
    #[test]
    fn everybody_waiting_with_all_threads_taken_comes_to_an_end() {
        ends(|| {
            scope(|s| {
                for k in 0..24usize {
                    s.spawn(move || {
                        for bytes in [LIMIT, LIMIT / 3, LIMIT / 48].into_iter().cycle().skip(k).take(3) {
                            let sum = quietly(k % 2 == 0, || with_room(bytes, || parts(7)));
                            assert_eq!(sum, (0..500).map(|i| i % 7).sum::<u64>());
                        }
                    });
                }
            })
        });
    }
    #[test]
    fn a_crash_gives_its_room_back() {
        ends(|| {
            for _ in 0..10 {
                let crash =
                    || with_room(LIMIT, || (0..64).into_par_iter().for_each(|k| assert!(k != 40, "on purpose")));
                assert!(catch_unwind(crash).is_err());
                assert!(with_room(LIMIT, || parts(7)) > 0);
            }
        });
    }
    #[test]
    fn who_has_room_gets_more_without_waiting() {
        let sum = ends(|| {
            with_room(LIMIT, || (1..65u64).into_par_iter().map(|k| with_room(LIMIT, || parts(k))).sum::<u64>())
        });
        assert_eq!(sum, (1..65u64).map(|k| (0..500).map(|i| i % k).sum::<u64>()).sum::<u64>());
    }
    #[test]
    fn without_threads_of_its_own_it_takes_no_job_that_waits_for_its_room() {
        ends(|| {
            let shared = ThreadPoolBuilder::new().num_threads(2).build().unwrap();
            let (begins, begun) = channel::<()>();
            let (asks, asked) = channel::<()>();
            let (takes, taken) = channel::<()>();
            scope(|s| {
                let shared = &shared;
                s.spawn(move || {
                    asked.recv().unwrap();
                    shared.install(move || {
                        takes.send(()).unwrap();
                        drop(room(LIMIT));
                    });
                });
                shared.install(move || {
                    let _room = room(LIMIT);
                    let first = move || begun.recv_timeout(Duration::from_secs(1)).is_ok();
                    let second = move || {
                        begins.send(()).ok();
                        asks.send(()).unwrap();
                        taken.recv().unwrap();
                    };
                    away(None, || rayon::join(first, second));
                    assert_eq!(away(None, rayon::current_num_threads), 1);
                });
            });
        });
    }
    #[test]
    fn work_inside_of_work_does_not_wait_for_itself() {
        let sum = ends(|| (1..65u64).into_par_iter().map(|k| with_room(LIMIT / 2, || parts(k))).sum::<u64>());
        assert_eq!(sum, (1..65u64).map(|k| (0..500).map(|i| i % k).sum::<u64>()).sum::<u64>());
    }
}
