use glam::{Quat, Vec3};
use skald_drive::{Air, Car, CarDesc, Force, Ground, Pedals, Spot, Surfaces, car::Help, surface::Flat};
use std::sync::Arc;

const DT: f32 = 1.0 / 60.0;
const WHEELED: [&str; 6] = ["hatchback", "muscle", "gt", "rally", "kart", "truck"];

struct Drive {
    car: Car,
    all: Surfaces,
    ground: u8,
}
impl Drive {
    fn new(text: &str, speed: f32) -> Self {
        let (d, t) = CarDesc::parse(text, &|_| None).unwrap();
        let mut car = Car::new(Arc::new(d), &t, Vec3::ZERO, Quat::IDENTITY);
        car.place(Vec3::ZERO, Quat::IDENTITY, speed);
        car.help = Help::level(0.0);
        Self { car, all: Surfaces::default(), ground: 0 }
    }
    fn of(name: &str, speed: f32) -> Self {
        Self::new(&format!("preset = '{name}'"), speed)
    }
    fn on(mut self, surface: &str) -> Self {
        self.ground = self.all.need(surface).unwrap();
        self
    }
    fn go(&mut self, pedals: Pedals, frames: usize) -> Force {
        self.car.pedals = pedals;
        let flat = Flat { surface: self.ground, wet: 0.0 };
        (0..frames).for_each(|_| self.car.step(DT, &flat, &self.all, &Air::default()));
        self.car.force()
    }
}
fn hold(steer: f32, throttle: f32) -> Pedals {
    Pedals { steer, throttle, direct: true, ..Default::default() }
}

#[test]
fn the_wheel_pushes_back_to_the_middle() {
    for name in WHEELED {
        let [left, mid, right] = [-0.1, 0.0, 0.1].map(|x| Drive::of(name, 15.0).go(hold(x, 0.1), 40).torque);
        println!("{name}: {left:.3} {mid:.3} {right:.3}");
        assert!((-0.98..=-0.08).contains(&right), "{name}: {right}");
        assert!((left + right).abs() < 0.08 && mid.abs() < 0.03, "{name}: {left} {mid} {right}");
    }
    for name in ["bike", "bicycle", "tank"] {
        let right = Drive::of(name, 8.0).go(hold(0.3, 0.1), 40).torque;
        assert!((-0.5..0.0).contains(&right), "{name}: {right}");
    }
}
#[test]
fn it_gets_light_before_the_front_lets_go() {
    for name in ["hatchback", "gt", "rally"] {
        let mut c = Drive::of(name, 25.0);
        let (mut most, mut slip) = (0.0f32, 0.0);
        for k in 0..120 {
            let now = -c.go(hold(k as f32 / 240.0, 0.2), 1).torque;
            if now > most {
                (most, slip) = (now, c.car.out.wheels[0].slip);
            }
        }
        let last = -c.go(hold(0.5, 0.2), 10).torque;
        println!("{name}: most {most:.3} at a slip of {slip:.2}, then {last:.3}");
        assert!(most > 0.4 && slip < 1.0, "{name}: {most} at {slip}");
        assert!(last < most * 0.9, "{name}: {last} after {most}");
    }
}
#[test]
fn a_standing_car_only_damps() {
    for name in WHEELED {
        for steer in [-1.0, 0.4, 1.0] {
            let f = Drive::of(name, 0.0).go(hold(steer, 0.0), 120);
            assert!(f.torque.abs() < 1e-3 && f.shake < 0.01 && f.damper > 0.5, "{name}: {f:?}");
        }
        let fast = Drive::of(name, 20.0).go(hold(0.0, 0.1), 60);
        assert!(fast.damper < 0.3, "{name}: {fast:?}");
    }
}
#[test]
fn another_ground_is_no_jump() {
    for name in ["gt", "kart"] {
        let mut c = Drive::of(name, 25.0);
        let mut was = c.go(hold(0.08, 0.3), 40);
        for k in 0..240 {
            if k % 12 == 0 {
                c.ground = ["ice", "asphalt", "gravel", "kerb", "grass"].map(|n| c.all.need(n).unwrap())[k / 12 % 5];
            }
            let now = c.go(hold(0.08, 0.3), 1);
            assert!((now.torque - was.torque).abs() <= 0.2001, "{name}, {k}: {was:?} {now:?}");
            assert!((now.shake - was.shake).abs() < 0.35, "{name}, {k}: {was:?} {now:?}");
            was = now;
        }
    }
}
#[test]
fn whatever_happens_it_stays_within_its_limits() {
    let all: String = ["strength", "trail", "pull", "damper", "kerb", "loose", "bumps", "locked", "limiter", "hit"]
        .map(|k| format!("{k} = 4\n"))
        .concat();
    let mut seed = 7u32;
    let mut dice = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) as f32 / 16_777_216.0
    };
    for name in ["gt", "kart", "truck", "bike", "tank"] {
        let mut c = Drive::new(&format!("preset = '{name}'\n[steering.force]\n{all}"), 10.0);
        for k in 0..900 {
            match k % 90 {
                0 => c.car.place(Vec3::Y * dice(), Quat::from_rotation_y(dice() * 6.0), dice() * 130.0 - 30.0),
                30 => c.car.struck(dice() * 1e9),
                60 => c.car.s.vel.x = [f32::NAN, 1e9, 60.0][k / 90 % 3],
                _ => {}
            }
            c.ground = (dice() * 13.0) as u8;
            let (throttle, brake, hand) = (dice(), dice() * (k / 20 % 2) as f32, (dice() > 0.95) as u8 as f32);
            let p = Pedals { throttle, brake, hand, ..hold(dice() * 2.0 - 1.0, 0.0) };
            let f = c.go(p, 1);
            assert!(f == f.safe() && f.torque.abs() <= 1.0, "{name}, {k}: {f:?}");
        }
    }
}
#[test]
fn the_ground_the_brakes_and_the_engine_shake_it() {
    let over = |text: &str, ground: &str| Drive::new(text, 20.0).on(ground).go(hold(0.0, 0.2), 40);
    let gt = "preset = 'gt'";
    assert!(over(gt, "asphalt").shake < 0.05);
    for ground in ["kerb", "gravel", "grass", "cobbles"] {
        let f = over(gt, ground);
        println!("{ground}: {f:?}");
        assert!(f.shake > 0.1 && (8.0..=60.0).contains(&f.shake_hz), "{ground}: {f:?}");
    }
    let calm = over(&format!("{gt}\n[steering.force]\nloose = 0\nbumps = 0"), "grass");
    assert!(calm.shake < 0.01, "{calm:?}");

    let mut c = Drive::new(&format!("{gt}\n[brakes]\nabs = false\ntorque = 9000"), 25.0);
    let locked = c.go(Pedals { brake: 1.0, direct: true, ..Default::default() }, 15);
    assert!(locked.shake > 0.15, "{locked:?}");

    let mut c = Drive::of("gt", 0.0);
    c.car.auto = false;
    c.car.shift_to_gear(0);
    c.go(hold(0.0, 1.0), 180);
    let limiter = (0..60).map(|_| c.go(hold(0.0, 1.0), 1).shake).fold(0.0, f32::max);
    assert!((0.02..0.2).contains(&limiter), "{limiter}");

    let mut c = Drive::of("gt", 15.0);
    c.car.struck(8.0);
    assert!(c.go(hold(0.0, 0.1), 2).shake > 0.3);
    assert!(c.go(hold(0.0, 0.1), 90).shake < 0.05);
}
struct Split(u8);
impl Ground for Split {
    fn cast(&self, from: Vec3, dir: Vec3, max: f32) -> Option<Spot> {
        let at = from.x + dir.x * (-from.y / dir.y);
        Flat { surface: if at > 0.0 { self.0 } else { 0 }, wet: 0.0 }.cast(from, dir, max)
    }
}
#[test]
fn braking_with_one_side_on_ice_pulls_to_the_other() {
    let mut c = Drive::of("gt", 25.0);
    let ground = Split(c.all.need("ice").unwrap());
    c.car.pedals = Pedals { brake: 0.6, direct: true, ..Default::default() };
    (0..5).for_each(|_| c.car.step(DT, &ground, &c.all, &Air::default()));
    assert!(c.car.force().torque < -0.02, "{:?}", c.car.force());
}
#[test]
fn the_front_wheels_follow_a_steering_wheel_at_once_and_a_stick_as_before() {
    let with = |direct: bool, frames: usize| {
        let mut c = Drive::of("gt", 40.0);
        c.car.help = Help::level(1.0);
        c.go(Pedals { direct, ..hold(1.0, 0.0) }, frames);
        c.car.s.steer / c.car.desc.steering.lock.to_radians()
    };
    assert!(with(true, 3) > 0.99 && with(false, 30) < 0.6, "{} {}", with(true, 3), with(false, 30));
    let mut c = Drive::of("gt", 10.0);
    c.car.hold_wheel(90.0, None);
    let p = c.car.pedals;
    c.go(p, 6);
    let (d, now) = (&c.car.desc.steering, c.car.s.steer.to_degrees());
    assert!((now - 90.0 / (d.turns * 180.0) * d.lock).abs() < 0.05, "{now}");
}
#[test]
fn a_wheel_turns_as_far_as_the_one_in_the_cockpit_if_it_can() {
    let mut c = Drive::of("gt", 0.0).car;
    assert_eq!(c.lock_turn(), 360.0);
    for (degrees, range, steer) in [
        (90.0, Some(900.0), 0.25),
        (360.0, Some(900.0), 1.0),
        (-430.0, Some(900.0), -1.0),
        (135.0, Some(540.0), 0.5),
        (270.0, Some(540.0), 1.0),
        (90.0, None, 0.25),
        (90.0, Some(0.0), 0.25),
        (f32::NAN, Some(900.0), 0.0),
    ] {
        c.hold_wheel(degrees, range);
        assert!((c.pedals.steer - steer).abs() < 1e-6 && c.pedals.direct, "{degrees} of {range:?}: {:?}", c.pedals);
    }
}
#[test]
fn what_the_hands_feel_changes_nothing_for_the_car() {
    let run = |more: &str| {
        let mut c = Drive::new(&format!("preset = 'gt'\n{more}"), 20.0).on("kerb");
        for k in 0..240 {
            let steer = (k as f32 * 0.07).sin() * 0.5;
            c.go(Pedals { steer, throttle: 0.6, ..Default::default() }, 1);
        }
        c.car
    };
    let (a, b) = (run(""), run("[steering.force]\nstrength = 0\ntrail = 3\nkerb = 0"));
    assert_eq!(a.s, b.s);
    assert!(a.force() != b.force() && b.force().torque == 0.0, "{:?} {:?}", a.force(), b.force());
}
