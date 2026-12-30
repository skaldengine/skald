use parking_lot::{Condvar, Mutex};

pub(super) struct Once<K> {
    now: Mutex<Vec<K>>,
    free: Condvar,
}
impl<K> Default for Once<K> {
    fn default() -> Self {
        Self { now: Mutex::new(vec![]), free: Condvar::new() }
    }
}
pub(super) struct Turn<'a, K: PartialEq> {
    of: &'a Once<K>,
    key: K,
    pub waited: bool,
}
impl<K: PartialEq + Clone> Once<K> {
    pub fn enter(&self, key: K) -> Turn<'_, K> {
        let mut now = self.now.lock();
        let mut waited = false;
        while now.contains(&key) {
            waited = true;
            self.free.wait(&mut now);
        }
        now.push(key.clone());
        Turn { of: self, key, waited }
    }
}
impl<K: PartialEq> Drop for Turn<'_, K> {
    fn drop(&mut self) {
        self.of.now.lock().retain(|k| *k != self.key);
        self.of.free.notify_all();
    }
}

#[test]
fn whoever_wants_the_same_waits_and_knows_it() {
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    let (once, inside) = (Once::default(), AtomicUsize::new(0));
    let first = once.enter(1);
    assert!(!first.waited && !once.enter(2).waited, "something else waits for nobody");
    std::thread::scope(|s| {
        let late = s.spawn(|| {
            let turn = once.enter(1);
            (turn.waited, inside.load(SeqCst))
        });
        while !late.is_finished() && !once.free.notify_one() {
            std::thread::yield_now();
        }
        inside.store(1, SeqCst);
        drop(first);
        assert_eq!(late.join().unwrap(), (true, 1));
    });
    assert!(!once.enter(1).waited);
}
