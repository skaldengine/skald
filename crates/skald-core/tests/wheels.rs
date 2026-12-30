mod support;

use glam::{Mat4, Quat, Vec3};
use skald_core::script::Game;
use support::{game, run};

const SCENE: &str = "preload = [\"own\"]\n[[entity]]\npos = [0, -0.5, 0]\n\
                 collider = { shape = \"box\", size = [2000, 0.5, 2000] }";
const SCRIPT: &str = "car = world:spawn({ name = \"car\", car = \"own\" })";
const CAR: &str = "preset = \"gt\"\n[front]\nwheel = \"worm\"\n[rear]\nwheel = \"worm\"\n";

fn turned(g: &Game) -> Vec<(f32, f32)> {
    let w = g.world.borrow();
    let v = w.garage.as_ref().unwrap().cars.values().next().unwrap();
    let one = |id: &u32| {
        let e = w.get(*id).unwrap();
        let (_, was, _) = e.prev.to_scale_rotation_translation();
        let axle = e.rot * Vec3::X;
        let rim: Quat = e.rot * was.inverse();
        let rim = if rim.w < 0.0 { -rim } else { rim };
        (was.angle_between(e.rot).to_degrees(), rim.to_scaled_axis().dot(axle) * axle.x.signum())
    };
    v.wheels.iter().map(one).collect()
}

#[test]
fn the_picture_never_learns_that_a_wheel_turned_further_than_its_blur_can_follow() {
    let a = game("spokes", &[("scenes/s.toml", SCENE), ("scripts/s.luau", SCRIPT), ("cars/own.toml", CAR)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 60);
    let mut at = |speed: f32| {
        g.eval(&format!("car.car:place(v3(0, 0, 0), 0, {speed})")).unwrap();
        run(&mut g, &a, 3);
        turned(&g)
    };
    let slow = at(6.0);
    assert!(slow.iter().all(|t| (4.0..29.0).contains(&t.0)), "{slow:?}");
    for speed in [51.0, 90.0] {
        let fast = at(speed);
        assert!(fast.iter().all(|t| (t.0 - 30.0).abs() < 1.0), "{speed} m/s: {fast:?}");
        assert!(fast.iter().zip(&slow).all(|(a, b)| a.1 * b.1 > 0.0), "{speed} m/s runs backwards: {fast:?}");
    }
    let back = at(-20.0);
    assert!(back.iter().zip(&slow).all(|(a, b)| a.1 * b.1 < 0.0), "{back:?}");
    let before = g.world.borrow().moment();
    run(&mut g, &a, 1);
    let truth: Vec<Mat4> = wheels(&g);
    let mut shown = g.world.borrow_mut().glide(&before, 0.5, None, 1.0 / 60.0);
    g.world.borrow_mut().settle_glide(&mut shown);
    assert_eq!(truth, wheels(&g), "the last pose is not back");
}
fn wheels(g: &Game) -> Vec<Mat4> {
    let w = g.world.borrow();
    let v = w.garage.as_ref().unwrap().cars.values().next().unwrap();
    v.wheels.iter().map(|id| w.get(*id).unwrap().prev).collect()
}

#[test]
fn a_script_pushes_a_car_like_any_loose_body() {
    let a = game("pushed", &[("scenes/s.toml", SCENE), ("scripts/s.luau", SCRIPT), ("cars/own.toml", CAR)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 400);
    assert_eq!(g.eval("return car.asleep").unwrap(), "true");
    let mut after = |code: &str, frames: usize, says: &str| -> f32 {
        g.eval(code).unwrap();
        run(&mut g, &a, frames);
        g.eval(&format!("return {says}")).unwrap().parse().unwrap()
    };
    let stood = after("", 1, "car.pos.y");
    let up = after("car:kick(v3(0, car.mass * 4, 0))", 1, "car.speed.y");
    assert!((3.0..4.5).contains(&up), "{up}");
    assert!(after("", 15, "car.pos.y") > stood + 0.4);
    after("", 300, "car.pos.y");
    assert!(after("car:push(v3(3, 0, 0))", 1, "car.speed.x") > 2.0);
    after("", 300, "car.pos.y");
    assert!(after("car:torque(v3(0, 1e6, 0))", 1, "car.spin.y") > 1.0);
    after("", 300, "car.pos.y");
    assert!(after("car.speed = car.car.forward * 10", 1, "car.car.speed") > 9.0);
    let still = after("car.car:place(v3(0, 0, 0), 0, 0) car:push(v3(0 / 0, 0, 0))", 5, "car.speed.x");
    assert!(still.abs() < 0.5, "{still}");
}
#[test]
fn a_push_beside_the_middle_turns_the_car() {
    let a = game("beside", &[("scenes/s.toml", SCENE), ("scripts/s.luau", SCRIPT), ("cars/own.toml", CAR)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 60);
    g.eval("car:kick(v3(0, 0, -car.mass), car.pos + v3(1, 0.4, 0))").unwrap();
    run(&mut g, &a, 1);
    let spin: f32 = g.eval("return car.spin.y").unwrap().parse().unwrap();
    assert!(spin > 0.1, "a push on the right turns it to the left: {spin}");
}
