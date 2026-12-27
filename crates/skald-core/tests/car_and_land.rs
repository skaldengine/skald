mod support;

use glam::Vec3;
use skald_core::{
    assets::{Assets, Height},
    script::Game,
};
use std::{fmt::Write, sync::Arc};
use support::{game, run};

const STEEP: &str = "size = 256\nseed = 5\nbase = 20\n[[layer]]\nname = \"waves\"\nkind = \"rough\"\nheight = 3\n\
                     size = 14\noctaves = 2\n";
const GENTLE: &str = "size = 256\nseed = 5\nbase = 20\n[[layer]]\nname = \"waves\"\nkind = \"rough\"\nheight = 0.6\n\
                      size = 14\noctaves = 2\n";
const HALF_A_CAR: f32 = 2.6;
const GAPS: [f32; 3] = [0.2, 3.0, 10.0];

fn world(name: &str, land: Option<&str>) -> (Assets, Game) {
    let on = if land.is_some() { "land = \"waves\"\n" } else { "" };
    let scene = format!("preload = [\"gt\"]\n{on}");
    let lies = land.unwrap_or(GENTLE);
    let a = game(name, &[("scenes/s.toml", &scene), ("scripts/s.luau", ""), ("lands/waves.toml", lies)]);
    let g = Game::new(&a, "s", Default::default()).unwrap();
    (a, g)
}
fn height(g: &Game) -> Arc<Height> {
    g.world.borrow().height.clone().expect("the scene has no land")
}
fn all<T>(g: &Game, f: impl Fn(&skald_core::cars::Vehicle) -> T) -> Vec<T> {
    g.world.borrow().garage.as_ref().unwrap().cars.values().map(f).collect()
}
fn spawn(g: &mut Game, lines: &[String]) {
    lines.chunks(60).for_each(|c| drop(g.eval(&c.concat()).unwrap()));
}
fn plates(h: &Height) -> Vec<Vec3> {
    let place = |k: usize| {
        let (x, z) = ((k % 24) as f32 * 8.0 - 92.0 + 0.37 * (k % 8) as f32, (k / 24) as f32 * 11.0 - 50.0);
        let under = (0..15 * 15).map(|i| h.at(x + (i % 15) as f32 * 0.25 - 1.75, z + (i / 15) as f32 * 0.5 - 3.5));
        Vec3::new(x, under.fold(f32::MIN, f32::max) + GAPS[k % 3], z)
    };
    (0..240).map(place).collect()
}
fn speeds_up(a: &Assets, g: &mut Game, tops: &[Vec3]) -> Vec<Vec<f32>> {
    let mut plates = vec![];
    let mut cars = vec![];
    for p in tops {
        plates.push(format!(
            "world:spawn({{ pos = v3({}, {}, {}), collider = {{ shape = 'box', size = {{ 2, 0.1, 3.5 }} }} }})\n",
            p.x,
            p.y - 0.1,
            p.z
        ));
        cars.push(format!("world:spawn({{ car = 'gt', pos = v3({}, {}, {}) }})\n", p.x, p.y + 0.02, p.z));
    }
    spawn(g, &plates);
    run(g, a, 5);
    spawn(g, &cars);
    let mut seen = vec![];
    for _ in 0..90 {
        run(g, a, 1);
        seen.push(all(g, |v| v.car.s.vel.y));
    }
    seen
}

#[test]
fn a_car_on_a_plate_does_not_feel_the_land_below_it() {
    let (a, mut g) = world("above", Some(STEEP));
    let tops = plates(&height(&g));
    let above = speeds_up(&a, &mut g, &tops);
    let (a, mut g) = world("bare", None);
    let bare = speeds_up(&a, &mut g, &tops);
    let mut pushed = String::new();
    for (k, p) in tops.iter().enumerate() {
        let apart = above.iter().zip(&bare).map(|(a, b)| (a[k] - b[k]).abs()).fold(0.0, f32::max);
        if apart > 0.02 {
            writeln!(pushed, "{} m above the land at {p}: {apart} m/s", GAPS[k % 3]).unwrap();
        }
    }
    assert!(pushed.is_empty(), "{} of {} cars were pushed\n{pushed}", pushed.lines().count(), tops.len());
    let still = above.last().unwrap().iter().fold(0.0f32, |a, v| a.max(v.abs()));
    assert!(still < 0.03, "a parked car still moves with {still} m/s");
}

#[test]
fn a_car_that_meets_the_land_with_its_body_is_stopped_by_it() {
    let (a, mut g) = world("bodies", Some(GENTLE));
    let h = height(&g);
    let cases = [("on its roof", 2.4, [0, 180]), ("nose first", 2.6, [-55, 0]), ("stuck in it", -0.25, [0, 0])];
    let mut cars = vec![];
    for k in 0..72 {
        let (x, z) = ((k % 9) as f32 * 16.0 - 64.0, (k / 9) as f32 * 16.0 - 56.0);
        let (_, high, [pitch, roll]) = cases[k % 3];
        let (y, yaw) = (h.at(x, z) + high, k * 37);
        cars.push(format!(
            "world:spawn({{ car = 'gt', pos = v3({x}, {y}, {z}), rot = {{ {yaw}, {pitch}, {roll} }} }})\n"
        ));
    }
    spawn(&mut g, &cars);
    let gaps = |g: &Game| {
        all(g, |v| {
            let p = v.car.s.pos.as_vec3();
            p.y - h.at(p.x, p.z)
        })
    };
    let (mut scraped, mut lowest) = (vec![false; cars.len()], vec![f32::MAX; cars.len()]);
    for _ in 0..300 {
        run(&mut g, &a, 1);
        scraped.iter_mut().zip(all(&g, |v| v.car.out.scrape.is_some())).for_each(|(s, now)| *s |= now);
        lowest.iter_mut().zip(gaps(&g)).for_each(|(l, now)| *l = l.min(now));
    }
    for (k, last) in gaps(&g).into_iter().enumerate() {
        let what = cases[k % 3].0;
        assert!(scraped[k], "car {k}, {what}, never touched the land with its body");
        assert!(lowest[k] > 0.05, "car {k}, {what}, sank to {} m", lowest[k]);
        assert!((0.2..HALF_A_CAR).contains(&last), "car {k}, {what}, ends {last} m above the land");
    }
}

#[test]
fn a_car_lands_on_the_land_after_a_jump() {
    let (a, mut g) = world("jumps", Some(GENTLE));
    let h = height(&g);
    let mut cars = vec![];
    for k in 0..24 {
        let (x, z) = (k as f32 * 8.0 - 92.0, 60.0);
        let y = h.at(x, z) + 3.0;
        cars.push(format!(
            "local e = world:spawn({{ car = 'gt', pos = v3({x}, {y}, {z}) }}) e.car:place(v3({x}, {y}, {z}), 0, 15)\n"
        ));
    }
    cars.iter().for_each(|c| spawn(&mut g, std::slice::from_ref(c)));
    let mut scraped = vec![false; cars.len()];
    for _ in 0..360 {
        run(&mut g, &a, 1);
        scraped.iter_mut().zip(all(&g, |v| v.car.out.scrape.is_some())).for_each(|(s, now)| *s |= now);
        for (k, gap) in all(&g, |v| v.car.origin().y - h.at(v.car.origin().x, v.car.origin().z)).iter().enumerate() {
            assert!(*gap > -0.5, "car {k} sank to {gap} m");
        }
    }
    let bottomed = scraped.iter().filter(|s| **s).count();
    assert!(bottomed > 18, "only {bottomed} of {} cars felt the land with their body", cars.len());
    let wheels = all(&g, |v| v.car.out.wheels.iter().filter(|w| w.touching).count());
    assert!(wheels.iter().filter(|w| **w >= 3).count() > 18, "wheels on the land: {wheels:?}");
}
