use parking_lot::{Condvar, Mutex};

pub(super) struct Once<K> {
    all: Mutex<Vec<(K, bool)>>,
    free: Condvar,
}
impl<K> Default for Once<K> {
    fn default() -> Self {
        Self { all: Mutex::new(vec![]), free: Condvar::new() }
    }
}
pub(super) struct Turn<'a, K: PartialEq> {
    of: &'a Once<K>,
    key: K,
    pub again: bool,
}
impl<K: PartialEq + Clone> Once<K> {
    pub fn enter(&self, key: K) -> Turn<'_, K> {
        let mut all = self.all.lock();
        while all.iter().any(|(k, busy)| *busy && *k == key) {
            self.free.wait(&mut all);
        }
        let known = all.iter().position(|(k, _)| *k == key);
        match known {
            Some(at) => all[at].1 = true,
            None => all.push((key.clone(), true)),
        }
        Turn { of: self, key, again: known.is_some() }
    }
}
impl<K: PartialEq> Drop for Turn<'_, K> {
    fn drop(&mut self) {
        if let Some(mine) = self.of.all.lock().iter_mut().find(|k| k.0 == self.key) {
            mine.1 = false;
        }
        self.of.free.notify_all();
    }
}

#[test]
fn whoever_wants_the_same_waits_and_knows_it() {
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    let (once, inside) = (Once::default(), AtomicUsize::new(0));
    let first = once.enter(1);
    assert!(!first.again && !once.enter(2).again, "something else waits for nobody");
    std::thread::scope(|s| {
        let late = s.spawn(|| {
            let turn = once.enter(1);
            (turn.again, inside.load(SeqCst))
        });
        while !late.is_finished() && !once.free.notify_one() {
            std::thread::yield_now();
        }
        inside.store(1, SeqCst);
        drop(first);
        assert_eq!(late.join().unwrap(), (true, 1));
    });
}
#[test]
fn whoever_looked_too_early_and_comes_too_late_knows_it_as_well() {
    let once = Once::default();
    drop(once.enter(1));
    for _ in 0..2 {
        let late = once.enter(1);
        assert!(late.again, "somebody made the same before");
    }
    assert!(!once.enter(2).again, "nobody made this one");
    assert_eq!(once.all.lock().len(), 2, "each stands there once");
}
