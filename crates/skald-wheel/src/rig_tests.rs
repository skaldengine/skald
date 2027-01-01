use super::*;

fn wheel() -> Found {
    Found::new(0x046d, 0xc24f, "Wheel", Kind::Wheel).with(&[0, 1, 5, 6], 24, true)
}
fn rest() -> Raw {
    let mut r = Raw::default();
    (r.axes[1], r.axes[5], r.axes[6]) = (1.0, 1.0, 1.0);
    r
}
fn seen(raws: &[Raw]) -> Rig {
    let mut g = Rig::default();
    raws.iter().enumerate().for_each(|(k, r)| g.see(&[(wheel(), r.clone())], false, k as f64));
    g
}
fn turned(deg: f32) -> Raw {
    let mut r = rest();
    r.axes[0] = 0.5 + deg / 900.0;
    r
}

#[test]
fn a_wheel_drives_without_any_setup() {
    let mut r = turned(135.0);
    (r.axes[1], r.axes[5]) = (0.0, 0.5);
    let g = seen(&[rest(), rest(), r]);
    assert!((g.steer().unwrap() - 0.5).abs() < 1e-4 && (g.degrees().unwrap() - 135.0).abs() < 0.1);
    assert_eq!((g.value("Throttle"), g.value("Clutch"), g.range()), (1.0, 0.0, Some(900.0)));
    assert!((g.value("Brake") - 0.5).abs() < 1e-3);
}
#[test]
fn an_inverted_wheel_steers_the_other_way_round_in_every_number() {
    let mut g = seen(&[rest(), rest()]);
    g.dress(|_| (Profile::default(), Tune { invert: true, ..Default::default() }));
    g.see(&[(wheel(), turned(135.0))], false, 2.0);
    assert!((g.steer().unwrap() + 0.5).abs() < 1e-4 && (g.degrees().unwrap() + 135.0).abs() < 0.1);
    assert_eq!((g.value("SteerRight"), g.value("SteerLeft") > 0.2), (0.0, true));
}
#[test]
fn a_resting_wheel_leaves_the_steering_to_others() {
    let g = seen(&[turned(20.0), turned(20.0), turned(23.0)]);
    assert_eq!((g.in_hand(), g.steer()), (false, None));
    assert!(g.degrees().is_some());
}
#[test]
fn the_wheel_and_another_device_take_over_from_each_other_once() {
    let mut g = seen(&[rest(), rest(), turned(8.0)]);
    assert!(g.in_hand());
    let mut see = |deg, others, now| {
        g.see(&[(wheel(), turned(deg))], others, now);
        g.in_hand()
    };
    assert!(see(0.0, false, 3.0));
    assert!(!see(0.0, true, 3.1));
    assert!(!see(60.0, true, 3.2));
    assert!(!see(40.0, false, 3.4));
    assert!(!see(40.0, false, 4.0));
    assert!(!see(36.0, false, 4.1));
    assert!(see(46.0, false, 4.2));
}
#[test]
fn a_pedal_takes_over_only_when_it_goes_down() {
    let mut gas = rest();
    gas.axes[1] = 0.0;
    let mut g = seen(&[rest(), rest(), gas.clone()]);
    assert!(g.in_hand());
    g.see(&[(wheel(), gas.clone())], true, 4.0);
    g.see(&[(wheel(), gas)], false, 6.0);
    assert!(!g.in_hand());
}
#[test]
fn separate_pedals_and_a_handbrake_count_beside_the_wheel() {
    let feet = Found::new(0x1111, 1, "Pedals", Kind::Pedals).with(&[0, 1], 0, false);
    let hand = Found::new(0x2222, 2, "Handbrake", Kind::Handbrake).with(&[], 1, false);
    let mut g = Rig::default();
    let low = || Raw { axes: [0.0; AXES], ..Default::default() };
    g.see(&[(wheel(), rest()), (feet.clone(), low()), (hand.clone(), low())], false, 0.0);
    let (mut f, mut h) = (low(), low());
    f.axes[0] = 0.2;
    g.see(&[(wheel(), rest()), (feet.clone(), f.clone()), (hand.clone(), h.clone())], false, 0.5);
    f.axes[0] = 1.0;
    h.press(0, true);
    g.see(&[(wheel(), rest()), (feet, f), (hand, h)], false, 1.0);
    assert_eq!((g.value("Throttle"), g.value("Brake"), g.value("Handbrake")), (1.0, 0.0, 1.0));
    assert_eq!((g.value("2222_0002:Button1"), g.value("Button1")), (1.0, 0.0));
    g.see(&[(wheel(), rest())], false, 2.0);
    assert_eq!((g.value("Throttle"), g.parts().len()), (0.0, 1));
}
#[test]
fn a_bot_holds_a_wheel() {
    let h = Hold { degrees: -90.0, pedals: [1.0, 0.0, 0.0, 0.5], buttons: 4, hat: Some(90.0) };
    let g = Rig::holding(&h);
    assert!((g.degrees().unwrap() + 90.0).abs() < 0.1 && (g.steer().unwrap() + 1.0 / 3.0).abs() < 1e-3);
    assert_eq!(["Throttle", "Brake", "Button3", "HatRight"].map(|n| g.value(n)), [1.0, 0.0, 1.0, 1.0]);
    assert!((g.value("Handbrake") - 0.5).abs() < 1e-3);
}
#[test]
fn a_press_is_told_by_name_once() {
    let mut r = rest();
    r.press(4, true);
    let mut g = seen(&[rest(), r.clone()]);
    assert_eq!(g.fresh(), Some("Button5"));
    g.see(&[(wheel(), r)], false, 2.0);
    assert_eq!(g.fresh(), None);
}
#[test]
fn a_wheel_that_is_unplugged_lets_go() {
    let mut g = seen(&[rest(), rest(), turned(50.0)]);
    g.see(&[], false, 3.0);
    assert_eq!((g.in_hand(), g.steer(), g.degrees(), g.here()), (false, None, None, false));
}
#[test]
fn what_was_calibrated_goes_first() {
    let mut g = seen(&[rest(), rest()]);
    let fit = Fit { axis: 5, rest: 1.0, full: 0.4 };
    let steer = Some(Turn { axis: 0, left: 0.2, centre: 0.5, right: 0.8 });
    g.dress(|_| (Profile { steer, fits: [(Role::Throttle, fit)].into(), ..Default::default() }, Tune::default()));
    let mut r = turned(0.0);
    (r.axes[0], r.axes[5]) = (0.8, 0.4);
    g.see(&[(wheel(), r)], false, 3.0);
    assert_eq!((g.value("Throttle"), g.degrees()), (1.0, Some(450.0)));
}
