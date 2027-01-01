use super::*;
use crate::{Fake, Helm, Kind, MOST, Motor, RUNS};

const FULL: Force = Force { torque: 1.0, damper: 0.0, shake: 0.0, shake_hz: 0.0 };
const ID: &str = "0001_0002";

fn fake() -> Fake {
    let f = Fake::default();
    f.plug(Found::new(1, 2, "Wheel", Kind::Wheel).with(&[0, 1, 5], 10, true), Raw::default());
    f
}
fn order() -> Order {
    let helm = Helm { axis: 0, left: 0.0, right: 1.0, range: 900.0, invert: false };
    Order { id: ID.into(), force: FULL, strength: 1.0, helm, flip: Some(false), test: false }
}
fn ask(at: f64) -> Option<Ask> {
    Some((at, order()))
}
fn run(w: &mut Work<Fake>, from: f64, to: f64) {
    for k in (from * 100.0) as usize..=(to * 100.0) as usize {
        let now = k as f64 * 0.01;
        w.read(now);
        w.press(now, ask(now));
    }
}

#[test]
fn a_force_arrives_and_runs_out_when_the_thread_hangs() {
    let f = fake();
    let mut w = Work::new(f.clone());
    run(&mut w, 0.0, 1.0);
    assert!((f.felt(1.0).torque - MOST).abs() < 1e-3);
    assert!(f.felt(1.0 + RUNS * 0.5).torque > 0.0);
    assert_eq!(f.felt(1.0 + RUNS + 0.01), Force::NONE);
}
#[test]
fn a_game_that_hangs_lets_go_of_the_wheel() {
    let f = fake();
    let mut w = Work::new(f.clone());
    run(&mut w, 0.0, 1.0);
    w.press(1.05, ask(1.0));
    assert!(f.felt(1.05).torque > 0.0);
    w.press(1.12, ask(1.0));
    assert_eq!(f.felt(1.12), Force::NONE);
}
#[test]
fn nobody_asking_is_silence_at_once_and_a_soft_start_after() {
    let f = fake();
    let mut w = Work::new(f.clone());
    run(&mut w, 0.0, 1.0);
    w.press(1.01, None);
    assert_eq!(f.felt(1.01), Force::NONE);
    w.press(1.02, ask(1.02));
    w.press(1.03, ask(1.03));
    assert!(f.felt(1.03).torque < 0.05);
}
#[test]
fn a_device_comes_and_goes_while_running() {
    let f = fake();
    let mut w = Work::new(f.clone());
    assert_eq!(w.read(0.0).len(), 1);
    f.plug(Found::new(3, 4, "Pedals", Kind::Pedals), Raw::default());
    assert_eq!((w.read(1.0).len(), w.read(3.1).len()), (1, 2));
    run(&mut w, 3.2, 4.0);
    f.unplug(ID);
    assert_eq!(w.read(4.01).len(), 1);
    w.press(4.01, ask(4.01));
    assert_eq!(f.felt(4.01), Force::NONE);
}
struct Honest(Fake, Instant);
impl Honest {
    fn now(&self) -> f64 {
        self.1.elapsed().as_secs_f64()
    }
}
impl Bus for Honest {
    fn look(&mut self) -> Vec<Found> {
        self.0.look()
    }
    fn read(&mut self, id: &str) -> Option<Raw> {
        self.0.pass(self.now());
        self.0.read(id)
    }
    fn push(&mut self, id: &str, force: Force, _: f64) {
        let now = self.now();
        self.0.push(id, force, now);
    }
    fn rest(&mut self) {
        self.0.pass(self.now());
        self.0.rest();
    }
}
#[test]
fn the_real_thread_finds_the_way_of_the_force_also_on_a_full_machine() {
    let f = fake();
    f.motor(ID, Motor { pull: -6000.0, ..Default::default() });
    let w = Wheels::start(move || Some(Honest(f, Instant::now()))).unwrap();
    let begun = Instant::now();
    let found = loop {
        w.ask(Order { test: true, ..order() });
        thread::sleep(Duration::from_millis(3));
        if let Some((_, word)) = w.words().into_iter().find(|w| w.1 != Word::Unsure) {
            break word;
        }
        assert!(begun.elapsed() < Duration::from_secs(60), "the direction was not found");
    };
    assert_eq!(found, Word::Measured(true));
}
#[test]
fn the_thread_reads_and_lets_go_at_the_end() {
    let f = fake();
    let bus = f.clone();
    let w = Wheels::start(move || Some(bus)).unwrap();
    let begun = Instant::now();
    while w.devices().is_empty() && begun.elapsed() < Duration::from_secs(30) {
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(w.devices().len(), 1);
    w.ask(order());
    drop(w);
    while f.felt(0.0) != Force::NONE && begun.elapsed() < Duration::from_secs(60) {
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(f.felt(0.0), Force::NONE);
}
