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
