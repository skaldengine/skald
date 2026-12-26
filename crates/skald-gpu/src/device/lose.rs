use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

const AFTER: u32 = 120;

pub(crate) struct Lose {
    step: String,
    way: u8,
    seen: AtomicU32,
    at: AtomicU32,
}
impl Lose {
    pub(super) fn asked() -> Option<Self> {
        Self::read(&std::env::var("SKALD_LOSE").ok()?)
    }
    fn read(text: &str) -> Option<Self> {
        let (step, way) = text.trim().rsplit_once(' ')?;
        Some(Self { step: step.into(), way: way.parse().ok()?, seen: AtomicU32::new(0), at: AtomicU32::new(0) })
    }
    pub(super) fn meets(&self, step: &str, way: u8) -> bool {
        let met = way <= self.way && step == self.step;
        if met {
            self.seen.fetch_add(1, Relaxed);
        }
        met
    }
    pub(super) fn note(&self, n: u32) {
        self.at.store(n, Relaxed);
    }
    pub(super) fn done(&self) -> Option<u32> {
        (self.seen.load(Relaxed) >= AFTER).then(|| self.at.load(Relaxed))
    }
}

#[test]
fn a_stand_in_for_a_lost_card_waits_for_its_step_and_way() {
    let l = Lose::read("menu 1").unwrap();
    assert!(l.meets("menu", 1) && !l.meets("menu", 2) && !l.meets("draw", 0));
    assert_eq!(l.done(), None);
    assert!((1..AFTER).all(|_| l.meets("menu", 0)));
    l.note(7);
    assert_eq!(l.done(), Some(7));
    assert!(Lose::read("menu").is_none() && Lose::read("menu x").is_none());
}
