mod support;

use glam::Vec2;
use skald_core::{
    assets::Assets,
    input::{Force, Input, Seat},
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
    assert_eq!(held(&mut g, &a, Some(0.1)), [None; 4]);
    assert_eq!(g.eval("return car.car.direct").unwrap(), "false");
    held(&mut g, &a, None);
    assert_eq!(held(&mut g, &a, None), [None; 4]);

    g.eval("smooth = nil car.car.wheel_turn = 72").unwrap();
    held(&mut g, &a, None);
    assert_eq!(g.eval("return car.car.direct").unwrap(), "true");
    let turned: f32 = g.eval("return car.car.wheel_turn").unwrap().parse().unwrap();
    assert!((turned - 72.0).abs() < 0.5, "{turned}");
}

const TWO: &str = "a = world:spawn({ car = \"own\" }) b = world:spawn({ car = \"own\", pos = v3(300, 0, 0) })\n\
                   a.car:place(v3(0, 0, 0), 0, 20) b.car:place(v3(300, 0, 0), 0, 20)\n\
                   one, two = input:device(\"pad1\"), input:device(\"pad2\")\n\
                   function tick() if steer then steer() end end";

struct Two {
    a: Assets,
    g: Game,
}
impl Two {
    fn new(name: &str) -> Self {
        let a = game(name, &[("scenes/s.toml", SCENE), ("scripts/s.luau", TWO), ("cars/own.toml", CAR)]);
        let g = Game::new(&a, "s", Default::default()).unwrap();
        Self { a, g }
    }
    fn tick(&mut self, wheel: f32, other: Seat) -> [Option<Force>; 4] {
        let steer = Some(wheel);
        let mut seats = [Seat::default(); 6];
        seats[2] = Seat { here: true, mv: Vec2::new(wheel, 0.0), steer, ..Default::default() };
        seats[3] = Seat { here: true, ..other };
        let i = Input { mv: Vec2::new(wheel, 0.0), steer, seats: Some(seats.into()), ..frame() };
        self.g.tick(&self.a, i, [1920, 1080]).unwrap();
        self.g.world.borrow().desk.force
    }
    fn steer(&mut self, how: &str) {
        self.g.eval(&format!("steer = function() {how} end")).unwrap();
    }
    fn torque(&mut self, car: &str) -> f32 {
        self.g.eval(&format!("return {car}.car.wheel_force.torque")).unwrap().parse().unwrap()
    }
}
fn rim(steer: f32) -> Seat {
    Seat { steer: Some(steer), mv: Vec2::new(steer, 0.0), ..Default::default() }
}
fn stick(x: f32) -> Seat {
    Seat { mv: Vec2::new(x, 0.0), ..Default::default() }
}

#[test]
fn on_a_split_screen_a_wheel_feels_only_the_car_of_its_own_player() {
    let mut t = Two::new("hands_two");
    t.steer("a.car.steer = one.steer b.car.steer = two.steer or two.x");
    for other in [rim(-0.2), stick(-0.2)] {
        let mut force = [None; 4];
        for _ in 0..30 {
            force = t.tick(0.1, other);
        }
        let (own, far) = (t.torque("a"), t.torque("b"));
        assert!((force[0].unwrap().torque - own).abs() < 1e-4 && (own - far).abs() > 0.05, "{force:?} {own} {far}");
        assert_eq!(force[1..], [None; 3]);
    }
    t.g.eval("a.car.wheel_player = 1 b.car.wheel_player = 2").unwrap();
    for _ in 0..10 {
        let force = t.tick(0.1, rim(-0.2));
        assert!(force[0].is_some() && force[1..] == [None; 3], "{force:?}");
    }
    t.steer("b.car.steer = two.steer or two.x");
    for other in [rim(-0.2), stick(-0.2), stick(1.0)] {
        for _ in 0..30 {
            assert_eq!(t.tick(0.1, other), [None; 4], "out of the car, and the other one still drives");
        }
    }
}
#[test]
fn a_car_that_a_script_steers_never_pulls_at_the_wheel() {
    let mut t = Two::new("hands_script");
    for (how, wheel) in [("b.car.steer = 0", 0.0), ("b.car.steer = 1", 1.0), ("b.car.steer = -0.3", 0.3)] {
        t.steer(how);
        for _ in 0..30 {
            assert_eq!(t.tick(wheel, stick(0.0)), [None; 4], "{how}");
        }
    }
    t.steer("x = (x or 0) + 0.01 b.car.steer = math.sin(x)");
    for _ in 0..120 {
        assert_eq!(t.tick(0.5, stick(0.0)), [None; 4]);
    }
    t.steer("a.car.steer = input.steer");
    assert_eq!(t.tick(0.5, stick(0.0)), [None; 4]);
    for wheel in [0.5, 0.2, 0.0, -1.0] {
        assert!(t.tick(wheel, stick(0.0))[0].is_some(), "{wheel}");
    }
    t.g.eval("steer = nil").unwrap();
    assert_eq!(t.tick(0.5, stick(0.0)), [None; 4], "at once after getting out");
}
