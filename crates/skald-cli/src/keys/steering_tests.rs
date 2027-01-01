use super::{Keys, wheel::Wheel};
use glam::Vec2;
use skald_core::{
    input::{
        Actions, Device, Force, Input,
        wheel::{Fake, Found, Goal, Kind, Motor, Raw, WEAK, Wheels},
    },
    settings::{Desk, Pulls, Settings},
};
use std::{
    thread::sleep,
    time::{Duration, Instant},
};

const ID: &str = "046d_c24f";
const GAME: &str = "[[action]]
name = 'throttle'
analog = true
group = 'move'
keys = ['KeyW']
pad = ['RightTrigger2']";

struct Seat {
    fake: Fake,
    keys: Keys,
    desk: Desk,
    begun: Instant,
}
impl Seat {
    fn new() -> Self {
        Self::with(true)
    }
    fn with(force: bool) -> Self {
        let fake = Fake::default();
        let bus = fake.clone();
        let mut raw = Raw::default();
        [1, 5, 6].into_iter().for_each(|k| raw.axes[k] = 1.0);
        fake.plug(Found::new(0x046d, 0xc24f, "Test wheel", Kind::Wheel).with(&[0, 1, 5, 6], 24, force), raw);
        let keys = Keys { steering: Wheel::with(Wheels::start(move || Some(bus))), ..Default::default() };
        let settings = Settings { actions: Actions::with(GAME).unwrap().into(), ..Settings::builtin() };
        let desk = Desk { settings, ..Default::default() };
        Self { fake, keys, desk, begun: Instant::now() }
    }
    fn frame(&mut self) -> Input {
        self.keys.serve(&mut self.desk);
        let settings = self.desk.settings.clone();
        self.keys.take(0.016, &settings, false)
    }
    fn until(&mut self, what: &str, good: impl Fn(&Input, &Self) -> bool) -> Input {
        let begun = Instant::now();
        loop {
            let i = self.frame();
            if good(&i, self) {
                return i;
            }
            assert!(begun.elapsed() < Duration::from_secs(20), "{what}: {i:?}");
            sleep(Duration::from_millis(3));
        }
    }
    fn calm(&mut self) {
        self.until("the wheel is there", |_, s| !s.desk.wheel.is_empty());
        let begun = Instant::now();
        self.until("the first half second is over", |_, _| begun.elapsed() > Duration::from_millis(700));
    }
    fn felt(&self) -> Force {
        self.fake.felt(self.keys.steering.clock())
    }
}

#[test]
fn a_wheel_steers_and_another_device_takes_over() {
    let mut s = Seat::new();
    s.calm();
    assert_eq!((s.frame().steer, s.desk.settings.saved.wheel.as_str()), (None, ID));
    s.fake.axis(ID, 0, 0.65);
    s.fake.axis(ID, 1, 0.5);
    let i = s.until("it steers", |i, _| i.steer.is_some());
    assert!((i.steer.unwrap() - 0.5).abs() < 1e-3 && (i.mv.x - 0.5).abs() < 1e-3, "{i:?}");
    assert!((i.steer_turn.unwrap()[0] - 135.0).abs() < 0.1);
    let i = s.until("it drives", |i, _| i.pull[0] > 0.4);
    assert!((i.pull[0] - 0.5).abs() < 1e-3);
    s.keys.press("KeyA".into(), true);
    let i = s.frame();
    assert_eq!((i.steer, i.mv), (None, -Vec2::X));
    s.keys.press("KeyA".into(), false);
    assert_eq!(s.frame().steer, None);
    s.fake.unplug(ID);
    let i = s.until("it is gone", |_, s| s.desk.wheel.is_empty());
    assert_eq!((i.steer, i.pull[0]), (None, 0.0));
}
#[test]
fn a_force_arrives_and_stops_in_a_menu_and_without_focus() {
    let mut s = Seat::new();
    s.desk.settings.saved.devices.entry(ID.into()).or_default().profile.flip = Some(false);
    s.calm();
    s.fake.axis(ID, 0, 0.6);
    let pull = |s: &mut Seat| {
        let begun = Instant::now();
        loop {
            s.desk.force[0] = Some(Force { torque: 1.0, ..Force::NONE });
            s.frame();
            if s.felt().torque > 0.2 {
                return;
            }
            assert!(begun.elapsed() < Duration::from_secs(20), "no force");
            sleep(Duration::from_millis(3));
        }
    };
    let silent = |s: &mut Seat| {
        let begun = Instant::now();
        while s.felt() != Force::NONE {
            assert!(begun.elapsed() < Duration::from_secs(20), "the force stays");
            sleep(Duration::from_millis(3));
        }
    };
    pull(&mut s);
    assert!(s.felt().torque <= 0.4 * 0.7 + 1e-3);
    s.desk.seized = true;
    s.desk.force[0] = Some(Force { torque: 1.0, ..Force::NONE });
    s.frame();
    silent(&mut s);
    s.desk.seized = false;
    pull(&mut s);
    s.keys.clear();
    silent(&mut s);
    assert!(s.begun.elapsed() > Duration::from_millis(700));
}
#[test]
fn a_button_is_heard_and_a_pedal_is_measured() {
    let mut s = Seat::new();
    s.calm();
    s.desk.listen = Some(Device::Wheel);
    s.frame();
    s.fake.button(ID, 6, true);
    s.until("it is heard", |_, s| s.keys.heard.is_some());
    assert_eq!(s.keys.heard.take().as_deref(), Some("Button7"));
    s.desk.listen = None;
    s.desk.learn = Goal::of("brake");
    s.frame();
    s.fake.axis(ID, 6, 0.3);
    let begun = Instant::now();
    s.until("the pedal goes down", |_, _| begun.elapsed() > Duration::from_millis(100));
    s.fake.axis(ID, 6, 1.0);
    s.until("it is measured", |_, s| s.desk.learned.is_some());
    let fits = s.desk.settings.profile(ID).fits;
    let brake = fits.values().next().unwrap();
    assert!((brake.axis, brake.rest) == (6, 1.0) && (brake.full - 0.3).abs() < 1e-3, "{fits:?}");
}
#[test]
fn calibrating_finds_the_way_of_the_force_and_keeps_it() {
    let mut s = Seat::new();
    s.calm();
    s.desk.settings.set("steering.force_flip", "normal".to_string().into()).unwrap();
    s.fake.motor(ID, Motor { pull: -6000.0, ..Default::default() });
    (s.desk.seized, s.desk.learn) = (true, Goal::of("force"));
    s.until("it is measured", |_, s| {
        assert!(s.felt().torque.abs() <= WEAK + 1e-5);
        s.desk.learned.is_some()
    });
    assert_eq!((s.desk.learn, s.desk.settings.profile(ID).flip, s.desk.settings.tune().flip), (None, Some(true), None));
}
#[test]
fn a_wheel_that_stands_still_says_so_and_stays_weak() {
    let mut s = Seat::new();
    s.calm();
    assert_eq!(s.desk.pulls, Some(Pulls::Unknown));
    s.desk.learn = Goal::of("force");
    s.until("it is given up", |_, s| s.desk.learned.is_some());
    s.frame();
    assert_eq!((s.desk.missed, s.desk.learn, s.desk.pulls), (true, None, Some(Pulls::Unknown)));
    s.desk.settings.set("steering.force_flip", "reversed".into()).unwrap();
    s.frame();
    assert_eq!(s.desk.pulls, Some(Pulls::Reversed));
}
#[test]
fn a_wheel_without_force_has_nothing_to_find_out() {
    let mut s = Seat::with(false);
    s.calm();
    s.desk.learn = Goal::of("force");
    s.frame();
    assert_eq!((s.desk.learn, s.desk.learned), (None, Goal::of("force")));
    assert_eq!((s.felt(), s.desk.settings.profile(ID).flip), (Force::NONE, None));
    assert_eq!((s.desk.pulls, s.desk.missed), (None, false));
}
