mod support;

use skald_core::script::Game;
use skald_drive::car::State;
use support::{game, run};

const SCENE: &str = "assist = \"simulation\"\npreload = [\"gt\"]\n[[entity]]\npos = [0, -0.5, 0]\n\
                     collider = { shape = \"box\", size = [2000, 0.5, 2000] }\n";
const SCRIPT: &str = "
    car = world:spawn({ name = \"car\", car = \"gt\" })
    most = 0
    function tick() most = math.max(most, math.abs(car.car.angle)) end
";
const DRIVE: [(&str, usize); 5] = [
    ("", 400),
    ("car.car.throttle = 1", 240),
    ("car.car.throttle, car.car.steer, car.car.handbrake = 0, 1, 1 car.spin = v3(0, 5, 0)", 60),
    ("car.car.steer = 0", 600),
    ("car.car.throttle, car.car.steer, car.car.handbrake = 1, 0.3, 0", 240),
];

fn drive(far: usize) -> (u32, Vec<State>) {
    let rows: String = (0..far).map(|k| format!("{} 0 -900\n", 900 + k)).collect();
    let far_away = format!("{SCENE}[[place]]\nmodel = \"worm\"\nrows = \"\"\"\n{rows}\"\"\"\n");
    let scene = if far == 0 { SCENE } else { &far_away };
    let a = game(&format!("steady{far}"), &[("scenes/s.toml", scene), ("scripts/s.luau", SCRIPT)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let mut seen = vec![];
    for (k, (code, frames)) in DRIVE.into_iter().enumerate() {
        g.eval(code).unwrap();
        run(&mut g, &a, frames);
        assert_eq!(g.eval("return car.asleep").unwrap(), (k == 0 || k == 3).to_string(), "after part {k}");
        let w = g.world.borrow();
        seen.push(w.garage.as_ref().unwrap().cars.values().next().unwrap().car.s.clone());
    }
    let most: f32 = g.eval("return most").unwrap().parse().unwrap();
    assert!(most > 90.0, "the car only turned to {most} degrees, that is no spin");
    let id = *g.world.borrow().garage.as_ref().unwrap().cars.keys().next().unwrap();
    (id, seen)
}

#[test]
fn things_far_away_that_nobody_can_touch_do_not_change_a_drive() {
    let (id, alone) = drive(0);
    for far in [1, 9, 20] {
        let (other, seen) = drive(far);
        assert_eq!(other, id + far as u32, "the things have to come before the car, or this shows nothing");
        for (k, (a, b)) in alone.iter().zip(&seen).enumerate() {
            assert!(a == b, "{far} things far away change part {k} of the drive:\n{a:?}\n{b:?}");
        }
    }
}
