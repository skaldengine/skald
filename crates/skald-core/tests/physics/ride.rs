use super::support::Yard;

const SCENE: &str = "[[entity]]\nname = \"held\"\ncharacter = \"man\"\npos = [-1.9, 0, 20]\n\
                     [[entity]]\nname = \"buggy\"\ncar = \"gt\"\npos = [0, 0.05, 20]\n";

fn seated(name: &str) -> Yard {
    with(name, "")
}
fn with(name: &str, more: &str) -> Yard {
    started(Yard::new(name, &format!("{SCENE}{more}")))
}
fn started(mut y: Yard) -> Yard {
    y.eval(
        "shooter, ride = require('skald/shooter'), require('skald/shooter/ride')\n\
         shooter.quiet = true\n\
         r = ride.new(world:find('buggy'), { hp = 200, back = 2, seat = {\n\
             { drives = true, at = { -0.4, 0.45, 0 } }, { at = { 0.4, 0.45, 0 }, out = { 1.6, 0, 0 } },\n\
         } })\n\
         s = shooter.new(held, { team = 'red' })\n\
         go(function() while true do wait(0.001) shooter.update(1 / 60) end end)\n\
         s.command = { x = 0, y = 0, use = true }",
    );
    y.run(1.2);
    y
}

#[test]
fn a_shooter_drives_away() {
    let mut y = seated("ride_drive");
    assert_eq!(y.eval("return s.ride == r and s.place == 1 and held.seated == 1"), "true");
    y.eval("s.command = { x = 0, y = 1 }");
    y.run(2.0);
    assert!(y.num("r.car.speed") > 2.0, "{} m/s", y.num("r.car.speed"));
    assert!(y.num("dist(held.pos, r.e.pos)") < 1.5);
    assert_eq!(y.eval("return ride.armed(s)"), "false");
    y.eval("s.command = { x = 0, y = 0, use = true }");
    y.run(1.2);
    assert_eq!(y.eval("return s.ride == nil and held.mounted == nil and next(r.seats) == nil"), "true");
}

#[test]
fn a_shooter_drives_on_flat_ground_without_a_collider() {
    let beside = SCENE.replace("[-1.9, 0, 20]", "[78.1, 0, 20]").replace("[0, 0.05, 20]", "[80, 0.05, 20]");
    let mut y = started(Yard::new("ride_flat", &beside));
    assert_eq!(y.eval("return s.ride == r and held.seated == 1"), "true");
    y.eval("s.command = { x = 0, y = 1 }");
    y.run(2.0);
    assert!(y.num("r.car.speed") > 2.0, "{} m/s", y.num("r.car.speed"));
    assert!(y.num("math.abs(r.e.pos.y)") < 0.15, "{} m", y.num("r.e.pos.y"));
}

#[test]
fn a_steering_wheel_steers_a_vehicle_directly() {
    let mut y = seated("ride_wheel");
    y.eval("keys = require('skald/shooter/keys')\ns.command = function() return keys.read(input, s, 0, 0) end");
    let lock = y.num("r.car.lock_turn");
    for k in 0..40 {
        let turn = 100.0 * (k as f32 / 6.0).sin();
        y.hands(&format!("{{ steering = {{ turn = {turn}, throttle = 0.5 }} }}"), 1);
        assert_eq!(y.eval("return r.car.direct"), "true", "smoothed in frame {k}");
        let steer = y.num("r.car.steer");
        assert!((steer - turn / lock).abs() < 0.01, "frame {k}: {steer} for {turn} of {lock} degrees");
        assert!((y.num("r.car.throttle") - 0.5).abs() < 0.01);
    }
    y.hands("{ steering = { turn = 90, brake = 0.5, clutch = 0.5, handbrake = 0.5 } }", 20);
    for pedal in ["brake", "clutch", "handbrake"] {
        let got = y.num(&format!("r.car.{pedal}"));
        assert!((got - 0.5).abs() < 0.01, "{pedal}: {got}");
    }
    assert!((y.num("r.car.wheel_turn") - 90.0).abs() < 1.0);
    assert_eq!(y.eval("return input.wheel_force ~= nil"), "true");
}

#[test]
fn keys_and_sticks_steer_a_vehicle_softly() {
    let mut y = seated("ride_soft");
    y.eval("keys = require('skald/shooter/keys')\ns.command = function() return keys.read(input, s, 0, 0) end");
    for pad in [false, true] {
        y.hands("{ steering = { turn = 0, clutch = 1 } }", 2);
        assert_eq!(y.num("r.car.clutch"), 1.0);
        y.hands(&format!("{{ x = -1, y = 1, pad = {pad} }}"), 1);
        assert_eq!(y.eval("return r.car.direct"), "false");
        let steer = y.num("r.car.steer");
        assert!(steer < -0.01 && steer > -0.15, "pad {pad}: {steer}");
        assert_eq!((y.num("r.car.throttle"), y.num("r.car.clutch")), (1.0, 0.0));
        y.hands(&format!("{{ x = -1, throttle = 1, pad = {pad} }}"), 60);
        assert_eq!((y.num("r.car.steer"), y.num("r.car.throttle")), (-1.0, 0.0));
    }
}

#[test]
fn a_course_leads_round_a_corner_and_ends_there() {
    let mut y = seated("ride_course");
    y.eval("s.command = { x = 0, y = 0 }\ns.course = r.car:course({ v3(0, 0, -6), v3(26, 0, -6) }, { pace = 12 })");
    assert!((45.0..60.0).contains(&y.num("s.course.length")), "{} m", y.num("s.course.length"));
    y.run(3.0);
    assert!(y.num("r.car.speed") > 3.0, "{} m/s", y.num("r.car.speed"));
    assert!(y.num("math.abs(s.course.off)") < 1.5, "{} m beside the way", y.num("s.course.off"));
    y.run(15.0);
    let end = y.num("dist(r.e.pos, v3(26, 0, -6))");
    assert!(end < 4.0, "{end} m from the end, {}", y.eval("return tostring(r.e.pos)"));
    assert!(y.num("math.abs(r.car.speed)") < 0.3 && y.num("s.course.left") < 4.0);
}

#[test]
fn a_course_that_begins_behind_turns_the_car_first() {
    let mut y = seated("ride_turn");
    y.eval("s.command = { x = 0, y = 0 }\ns.course = r.car:course({ v3(-34, 0, 34) }, { pace = 9 })");
    assert_eq!(y.eval("return s.course.turning"), "true");
    y.run(25.0);
    assert_eq!(y.eval("return s.course.turning"), "false");
    let end = y.num("dist(r.e.pos, v3(-34, 0, 34))");
    assert!(end < 5.0, "{end} m from the end, {}, lost {}", y.eval("return tostring(r.e.pos)"), y.num("s.course.lost"));
}

#[test]
fn a_course_leads_round_a_friend() {
    let mate = "[[entity]]\nname = \"mate\"\ncharacter = \"man\"\npos = [0.2, 0, 0]\n";
    for (width, left) in [(8.0, 4.0), (3.0, 40.0)] {
        let mut y = with(&format!("ride_mate_{width}"), mate);
        y.eval(&format!(
            "s.command = {{ x = 0, y = 0 }}\nmate, near = world:find('mate'), 99\n\
             s.course = r.car:course({{ v3(0, 0, -30) }}, {{ pace = 8, width = {width} }})\n\
             s.course:mind({{ mate }})\n\
             go(function() while true do wait(0.001) near = math.min(near, dist(mate.pos, r.e.pos)) end end)"
        ));
        y.run(16.0);
        let near = y.num("near");
        assert!(near > 1.25, "{near} m from the middle of the car, way {width} m wide");
        assert!(y.num("s.course.left") < left, "{} m left, way {width} m wide", y.num("s.course.left"));
    }
}

#[test]
fn a_wreck_takes_everybody_with_it_and_comes_back() {
    let mut y = seated("ride_wreck");
    y.eval("s.command = { x = 0, y = 1 }");
    y.run(1.5);
    y.eval("ride.hurt(r, 150)");
    y.run(0.1);
    assert_eq!(y.eval("return s:dead() or r.wreck > 0"), "false");
    y.eval("ride.hurt(r, 150)");
    y.run(0.1);
    assert_eq!(y.eval("return s:dead() and s.ride == nil and r.wreck > 0"), "true");
    y.run(2.5);
    assert_eq!(y.eval("return r.wreck == 0 and r.hp == 200 and dist(r.e.pos, r.home.pos) < 0.5"), "true");
}
