use parking_lot::Mutex;
use std::time::Instant;

static WORK: Mutex<State> = Mutex::new(State { next: 0, done: 0, now: vec![] });

struct State {
    next: u64,
    done: u64,
    now: Vec<(u64, String, Instant)>,
}
pub struct Work {
    pub done: u64,
    pub now: Vec<(String, f32)>,
}
pub fn at_work() -> Work {
    let s = WORK.lock();
    Work { done: s.done, now: s.now.iter().map(|w| (w.1.clone(), w.2.elapsed().as_secs_f32())).collect() }
}

pub(super) struct AtWork(u64);
impl AtWork {
    pub fn on(what: String) -> Self {
        let mut s = WORK.lock();
        s.next += 1;
        let nr = s.next;
        s.now.push((nr, what, Instant::now()));
        Self(nr)
    }
}
impl Drop for AtWork {
    fn drop(&mut self) {
        let mut s = WORK.lock();
        s.now.retain(|w| w.0 != self.0);
        s.done += 1;
    }
}

#[test]
fn what_is_being_made_has_a_name_until_it_is_done() {
    let has = |w: &Work| w.now.iter().any(|n| n.0 == "making a test [of this]");
    let before = at_work().done;
    let one = AtWork::on("making a test [of this]".into());
    assert!(has(&at_work()));
    drop(one);
    let after = at_work();
    assert!(!has(&after) && after.done > before);
}
