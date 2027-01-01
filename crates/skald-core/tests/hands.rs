mod support;

use glam::Vec2;
use skald_core::{
    assets::Assets,
    input::{Force, Input},
    script::Game,
};
use support::{frame, game};

const SCENE: &str = "preload = [\"own\"]\n[[entity]]\npos = [0, -0.5, 0]\n\
                 collider = { shape = \"box\", size = [2000, 0.5, 2000] }";
const SCRIPT: &str = "car = world:spawn({ name = \"car\", car = \"own\" })\nsmooth = 1\n\
                 function tick() if smooth then car.car.steer = input.x * smooth end end";
const CAR: &str = "preset = \"gt\"\n[front]\nwheel = \"worm\"\n[rear]\nwheel = \"worm\"\n";

fn held(g: &mut Game, a: &Assets, steer: Option<f32>) -> [Option<Force>; 4] {
    turned(g, a, steer, None)
}
fn turned(g: &mut Game, a: &Assets, steer: Option<f32>, steer_turn: Option<[f32; 2]>) -> [Option<Force>; 4] {
    for _ in 0..30 {
        g.world.borrow_mut().desk.force = [None; 4];
        let i = Input { mv: Vec2::new(0.1, 0.0), steer, steer_turn, ..frame() };
        g.tick(a, i, [1920, 1080]).unwrap();
    }
    g.world.borrow().desk.force
}

#[test]
fn the_car_a_wheel_steers_pushes_back_and_follows_it() {
    let a = game("hands", &[("scenes/s.toml", SCENE), ("scripts/s.luau", SCRIPT), ("cars/own.toml", CAR)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    g.eval("car.car:place(v3(0, 0, 0), 0, 20)").unwrap();
    let force = held(&mut g, &a, Some(0.1));
    let f = force[0].expect("no force");
    assert!(f.torque < -0.05 && force[1..] == [None; 3], "{force:?}");
    assert_eq!(g.eval("return car.car.direct").unwrap(), "true");
    let told: f32 = g.eval("return car.car.wheel_force.torque").unwrap().parse().unwrap();
    assert!((told - f.torque).abs() < 1e-4, "{told} {f:?}");

    assert_eq!(g.eval("return car.car.lock_turn").unwrap(), "360");
    turned(&mut g, &a, Some(0.1), Some([45.0, 900.0]));
    let shown: f32 = g.eval("return car.car.wheel_turn").unwrap().parse().unwrap();
    assert!((shown - 45.0).abs() < 0.5, "{shown}");

    g.eval("car.car.wheel_player = 2").unwrap();
    let force = held(&mut g, &a, Some(0.1));
    assert!(force[1].is_some() && force[0].is_none(), "{force:?}");
    assert!(g.eval("car.car.wheel_player = 5").is_err());

    g.eval("car.car.wheel_player = nil smooth = 0.5").unwrap();
    assert!(held(&mut g, &a, Some(0.1))[0].is_some());
    assert_eq!(g.eval("return car.car.direct").unwrap(), "false");
    held(&mut g, &a, None);
    assert_eq!(held(&mut g, &a, None), [None; 4]);

    g.eval("smooth = nil car.car.wheel_turn = 72").unwrap();
    held(&mut g, &a, None);
    assert_eq!(g.eval("return car.car.direct").unwrap(), "true");
    let turned: f32 = g.eval("return car.car.wheel_turn").unwrap().parse().unwrap();
    assert!((turned - 72.0).abs() < 0.5, "{turned}");
}
