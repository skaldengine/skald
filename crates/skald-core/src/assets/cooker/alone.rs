use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    sync::{Condvar, Mutex, MutexGuard, PoisonError},
};

static BUSY: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());
static DONE: Condvar = Condvar::new();

fn busy() -> MutexGuard<'static, BTreeSet<PathBuf>> {
    BUSY.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(super) struct Alone<'a>(&'a Path);
impl<'a> Alone<'a> {
    pub fn with(out: &'a Path) -> Self {
        let mut b = DONE.wait_while(busy(), |b| b.contains(out)).unwrap_or_else(PoisonError::into_inner);
        b.insert(out.into());
        Self(out)
    }
}
impl Drop for Alone<'_> {
    fn drop(&mut self) {
        busy().remove(self.0);
        DONE.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        sync::atomic::{AtomicU32, Ordering::SeqCst},
        thread::{scope, sleep},
        time::Duration,
    };
    #[test]
    fn who_waited_finds_the_file_ready() {
        let (ready, made) = (AtomicU32::new(0), AtomicU32::new(0));
        let out = Path::new("alone/test/a.skm");
        scope(|s| {
            for _ in 0..8 {
                s.spawn(|| {
                    let _alone = Alone::with(out);
                    if ready.load(SeqCst) == 0 {
                        made.fetch_add(1, SeqCst);
                        sleep(Duration::from_millis(5));
                        ready.store(1, SeqCst);
                    }
                });
            }
        });
        assert_eq!(made.load(SeqCst), 1);
        let _first = Alone::with(out);
        let other = Path::new("alone/test/b.skm");
        let crash = || {
            let _alone = Alone::with(other);
            panic!("on purpose")
        };
        assert!(std::panic::catch_unwind(crash).is_err());
        drop(Alone::with(other));
    }
}
