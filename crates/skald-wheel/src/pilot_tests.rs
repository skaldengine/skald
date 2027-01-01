use super::*;
use crate::{Fake, Helm, Kind, MOST, Motor, STRONG, WEAK};

const ID: &str = "0001_0002";
const TICK: f64 = 0.004;
const SILENT: [Word; 0] = [];
const WRONG: Motor = Motor { pull: -6000.0, rub: 100.0, stick: 0.0, drag: 2.0, range: 900.0 };

#[derive(Clone, Copy, Debug)]
enum Clock {
    Even(f64),
    Holes { every: f64, late: f64, dice: u32 },
}
impl Clock {
    fn roll(dice: &mut u32) -> f64 {
        *dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (*dice >> 8) as f64 / (1u32 << 24) as f64
    }
    fn next(&mut self) -> (f64, f64) {
        match self {
            Self::Even(t) => (*t, 0.0),
            Self::Holes { every, late, dice } => {
                let (hole, slip) = (Self::roll(dice) < *every, Self::roll(dice) < *late);
                let wait = if hole { 0.05 + 0.1 * Self::roll(dice) } else { 0.004 + 0.012 * Self::roll(dice) };
                (wait, if slip { 0.1 * Self::roll(dice) } else { 0.0 })
            }
        }
    }
}

struct Drive {
    fake: Fake,
    work: Work<Fake>,
    flip: Option<bool>,
    test: bool,
    clock: Clock,
    now: f64,
    most: f32,
    far: f32,
}
fn spring(degrees: f32) -> f32 {
    -degrees / 100.0
}
fn free(_: f64, _: f32, _: f32) -> f32 {
    0.0
}
fn hold(to: impl Fn(f64) -> f32) -> impl Fn(f64, f32, f32) -> f32 {
    move |t, at, speed| 900.0 * (to(t) - at) - 60.0 * speed
}
fn bend(t: f64, secs: f64) -> f32 {
    let x = (t / secs).clamp(0.0, 1.0) as f32;
    x * x * x * (10.0 - 15.0 * x + 6.0 * x * x)
}
impl Drive {
    fn new(flip: Option<bool>, motor: Motor, force: bool) -> Self {
        let fake = Fake::default();
        fake.plug(Found::new(1, 2, "Wheel", Kind::Wheel).with(&[0, 1, 5], 10, force), Raw::default());
        fake.motor(ID, motor);
        Self {
            work: Work::new(fake.clone()),
            fake,
            flip,
            test: false,
            clock: Clock::Even(TICK),
            now: 0.0,
            most: 0.0,
            far: 0.0,
        }
    }
    fn put(&self, degrees: f32) {
        self.fake.axis(ID, 0, 0.5 + degrees / 900.0);
    }
    fn at(&self) -> f32 {
        self.fake.turned().0
    }
    fn run(&mut self, secs: f64, car: impl Fn(f64, f32) -> f32, hand: impl Fn(f64, f32, f32) -> f32) -> Vec<Word> {
        (self.most, self.far) = (0.0, 0.0);
        let begun = self.now;
        while self.now - begun < secs - 1e-6 {
            let (t, (at, speed)) = (self.now - begun, self.fake.turned());
            self.fake.hand(hand(t, at, speed));
            let force = Force { torque: car(t, at), ..Force::NONE };
            let helm = Helm { axis: 0, left: 0.0, right: 1.0, range: 900.0, invert: false };
            let o = Order { id: ID.into(), force, strength: 0.4, helm, flip: self.flip, test: self.test };
            self.work.read(self.now);
            let (wait, slip) = self.clock.next();
            self.now += slip;
            self.fake.pass(self.now);
            self.work.late = slip > LATE;
            self.work.press(self.now, Some((self.now, o)));
            self.most = self.most.max(self.fake.felt(self.now).torque.abs());
            self.far = self.far.max(at.abs());
            self.now += wait;
            self.fake.pass(self.now);
        }
        self.work.words.drain(..).map(|w| w.1).collect()
    }
}

fn calibrate(motor: Motor) -> (Vec<Word>, f32, f32) {
    calibrate_at(Clock::Even(TICK), motor)
}
fn calibrate_at(clock: Clock, motor: Motor) -> (Vec<Word>, f32, f32) {
    let mut d = Drive::new(None, motor, true);
    d.put(20.0);
    (d.test, d.clock) = (true, clock);
    let (mut most, mut far) = (0.0f32, 0.0f32);
    for _ in 0..1000 {
        let words = d.run(0.1, |_, _| 0.0, free);
        (most, far) = (most.max(d.most), far.max(d.far));
        if !words.is_empty() {
            return (words, most, far);
        }
    }
    (vec![], most, far)
}

#[test]
fn a_stiff_wheel_is_pushed_harder_while_calibrating_and_only_there() {
    for (pull, rub, top) in [(4200.0, 200.0, 0.1), (4200.0, 700.0, 0.2), (-4200.0, 700.0, 0.2), (4200.0, 950.0, STRONG)]
    {
        let (words, most, far) = calibrate(Motor { pull, rub, ..WRONG });
        assert_eq!(words, [Word::Measured(pull < 0.0)], "{pull} {rub}");
        assert!((most - top).abs() < 1e-3 && far < 35.0, "{pull} {rub}: {most} {far}");
    }
    let mut d = Drive::new(None, Motor { pull: 4200.0, rub: 700.0, ..WRONG }, true);
    d.put(60.0);
    assert_eq!(d.run(15.0, |_, at| spring(at), free), SILENT);
    assert!(d.most <= WEAK + 1e-5, "{}", d.most);
}
#[test]
fn a_strong_wheel_never_gets_more_than_the_first_step() {
    for pull in [26000.0, -26000.0] {
        let (words, most, far) = calibrate(Motor { pull, rub: 60.0, ..WRONG });
        assert_eq!(words, [Word::Measured(pull < 0.0)]);
        assert!(most <= 0.1 + 1e-5 && far < 90.0, "{pull}: {most} {far}");
    }
}
#[test]
fn a_wheel_that_does_not_move_at_all_is_given_up_and_stays_weak() {
    let mut d = Drive::new(None, Motor { pull: 0.0, ..WRONG }, true);
    d.put(20.0);
    d.test = true;
    assert_eq!(d.run(4.0, |_, _| 0.0, free), [Word::Unsure]);
    assert!((d.most - STRONG).abs() < 1e-5, "{}", d.most);
    d.test = false;
    assert_eq!(d.run(8.0, |_, at| spring(at) * 9.0, free), SILENT);
    assert!(d.most <= WEAK + 1e-5, "{}", d.most);
}
#[test]
fn a_wheel_that_breaks_loose_is_let_go_at_once() {
    let (words, most, far) = calibrate(Motor { pull: 26000.0, rub: 500.0, stick: 5500.0, ..WRONG });
    assert_eq!(words, [Word::Unsure]);
    assert!(most <= STRONG + 1e-5 && far < 90.0, "{most} {far}");
}
#[test]
fn the_way_of_the_force_is_found_before_it_is_strong() {
    for (pull, flip) in [(4200.0, false), (6000.0, false), (26000.0, false), (-4200.0, true), (-26000.0, true)] {
        let mut d = Drive::new(None, Motor { pull, ..WRONG }, true);
        d.put(60.0);
        assert_eq!(d.run(0.5, |_, at| spring(at), free), SILENT, "{pull}");
        assert!(d.most <= WEAK + 1e-5 && d.far < 100.0, "{pull}: {} {}", d.most, d.far);
        assert_eq!(d.run(5.0, |_, at| spring(at), free), [Word::Measured(flip)], "{pull}");
        assert!(d.at().abs() < 20.0 && d.far < 130.0, "{pull}: {} {}", d.at(), d.far);
        d.put(60.0);
        assert_eq!(d.run(1.0, |_, at| spring(at), hold(|_| 60.0)), SILENT);
        assert!(d.most > WEAK, "{pull}: {}", d.most);
    }
}
#[test]
fn a_wheel_held_tight_stays_weak_and_is_asked_again() {
    let mut d = Drive::new(None, Motor { pull: 0.0, ..WRONG }, true);
    d.put(60.0);
    assert_eq!(d.run(12.0, |_, at| spring(at), free), SILENT);
    assert!(d.most > 0.1 && d.most <= WEAK + 1e-5, "{}", d.most);
    d.fake.motor(ID, WRONG);
    assert_eq!(d.run(8.0, |_, at| spring(at), free), [Word::Measured(true)]);
}
#[test]
fn a_wheel_without_force_is_left_alone() {
    let mut d = Drive::new(None, WRONG, false);
    d.put(60.0);
    assert_eq!(d.run(3.0, |_, at| spring(at), free), SILENT);
    assert_eq!((d.most, d.at().round()), (0.0, 60.0));
}
#[test]
fn a_wheel_that_runs_away_is_stopped_and_turned_round() {
    for at in [10.0, -10.0, 450.0] {
        let mut d = Drive::new(Some(false), WRONG, true);
        d.put(at);
        assert_eq!(d.run(7.0, |_, at| spring(at), free), [Word::Turned(true)], "{at}");
        assert!(d.at().abs() < 30.0, "{at}: {}", d.at());
    }
}
#[test]
fn a_wheel_that_contradicts_itself_gets_no_force() {
    let mut d = Drive::new(Some(false), WRONG, true);
    let mut words = vec![];
    for pull in [-6000.0, 6000.0, -6000.0] {
        d.fake.motor(ID, Motor { pull, ..WRONG });
        d.put(10.0);
        words.extend(d.run(7.0, |_, at| spring(at), free));
    }
    assert_eq!(words, [Word::Turned(true), Word::Turned(false), Word::Off]);
    assert_eq!(d.run(1.0, |_, _| 1.0, free), SILENT);
    assert_eq!(d.most, 0.0);
    d.flip = None;
    assert_eq!(d.run(7.0, |_, at| spring(at), free), [Word::Measured(true)]);
}
#[test]
fn corners_drifts_and_spins_are_no_reason_to_turn_it_round() {
    let corner = |secs: f64, far: f32| move |t: f64| far * (bend(t % 5.0 - 0.5, secs) - bend(t % 5.0 - 3.6, 0.8));
    for (secs, far) in [(0.3, 180.0), (0.8, 180.0), (0.8, 445.0), (2.0, 180.0), (2.0, 445.0)] {
        let mut d = Drive::new(Some(false), Motor::default(), true);
        assert_eq!(d.run(25.0, |_, at| spring(at), hold(corner(secs, far))), SILENT, "{secs} {far}");
        assert!(d.most > 0.4 * MOST - 0.01 && d.far > far - 10.0, "{secs} {far}: {} {}", d.most, d.far);
    }
    let mut d = Drive::new(Some(false), Motor::default(), true);
    let sway = |t: f64| (t * 2.0).sin() as f32;
    assert_eq!(d.run(20.0, |t, at| sway(t) + at / 300.0, hold(|t| 200.0 * sway(t))), SILENT);
    assert_eq!(d.run(20.0, |t, _| (t * 5.0).sin() as f32, free), SILENT);
}
fn wheels() -> impl Iterator<Item = Motor> {
    [(4200.0, 200.0), (6000.0, 100.0), (12000.0, 60.0), (26000.0, 60.0)]
        .into_iter()
        .flat_map(|(pull, rub)| [Motor { pull, rub, ..WRONG }, Motor { pull: -pull, rub, ..WRONG }])
}
fn drives(clock: Clock) {
    let name = format!("{clock:?}");
    for at in [10.0, 450.0] {
        let mut d = Drive { clock, ..Drive::new(Some(false), WRONG, true) };
        d.put(at);
        assert_eq!(d.run(12.0, |_, at| spring(at), free), [Word::Turned(true)], "{name} {at}");
    }
    let mut d = Drive { clock, ..Drive::new(Some(false), Motor::default(), true) };
    let corner = |t: f64| 445.0 * (bend(t % 5.0 - 0.5, 0.8) - bend(t % 5.0 - 3.6, 0.8));
    assert_eq!(d.run(20.0, |_, at| spring(at), hold(corner)), SILENT, "{name}");
    let sway = |t: f64| (t * 2.0).sin() as f32;
    assert_eq!(d.run(20.0, |t, at| sway(t) + at / 300.0, hold(|t| 200.0 * sway(t))), SILENT, "{name}");
}
#[test]
fn a_thread_that_only_comes_by_every_77_milliseconds_still_finds_the_way() {
    let often = (0..6).map(|dice| Clock::Holes { every: 1.0, late: 0.0, dice });
    for clock in often.chain([Clock::Even(0.077)]) {
        for m in wheels().chain([Motor { pull: -4200.0, rub: 700.0, ..WRONG }]) {
            assert_eq!(calibrate_at(clock, m).0, [Word::Measured(m.pull < 0.0)], "{clock:?} {m:?}");
        }
    }
    drives(Clock::Even(0.077));
}
#[test]
fn a_game_that_hangs_while_calibrating_costs_no_three_seconds() {
    let mut d = Drive::new(None, WRONG, true);
    d.put(20.0);
    d.test = true;
    assert_eq!(d.run(0.5, |_, _| 0.0, free), SILENT);
    assert!(d.work.pilot.busy());
    d.work.pilot.let_go();
    assert_eq!(d.run(2.4, |_, _| 0.0, free), [Word::Measured(true)]);
}
#[test]
fn a_clock_of_sixteen_milliseconds_is_good_enough() {
    for m in wheels() {
        let (words, most, _) = calibrate_at(Clock::Even(0.016), m);
        assert_eq!(words, [Word::Measured(m.pull < 0.0)], "{m:?}");
        assert!(most <= 0.1 + 1e-5, "{m:?}: {most}");
    }
    let stiff = Motor { pull: -4200.0, rub: 700.0, ..WRONG };
    assert_eq!(calibrate_at(Clock::Even(0.016), stiff).0, [Word::Measured(true)]);
    drives(Clock::Even(0.016));
}
#[test]
fn a_thread_that_hangs_now_and_then_measures_the_same() {
    for dice in 0..12 {
        let clock = Clock::Holes { every: 0.01, late: 0.01, dice };
        for m in wheels() {
            assert_eq!(calibrate_at(clock, m).0, [Word::Measured(m.pull < 0.0)], "{dice} {m:?}");
        }
        drives(clock);
    }
}
#[test]
fn not_even_a_thread_that_hangs_all_the_time_finds_the_wrong_way() {
    for dice in 0..60 {
        let clock = Clock::Holes { every: 0.15, late: 0.1, dice };
        for m in wheels() {
            let (words, most, _) = calibrate_at(clock, m);
            assert!([Word::Measured(m.pull < 0.0), Word::Unsure].contains(&words[0]), "{dice} {m:?}: {words:?}");
            assert!(most <= STRONG + 1e-5);
        }
    }
}
