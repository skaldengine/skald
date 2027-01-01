#[allow(dead_code)]
mod support;

use skald_core::{
    assets::{Assets, Height},
    cars::Vehicle,
    script::Game,
};
use support::{game, place, run};

const PLATE: &str = "[[entity]]\nname = \"plate\"\npos = [0, -0.5, 0]\n\
                     collider = { shape = \"box\", size = [500, 0.5, 500] }\n";
const BELOW: &str = "width = 12\ncolumns = \"x z y\"\npoints = \"\"\"\n0 0 -3\n0 -150 -3\n60 -220 -3\n160 -220 -3\n\
                     220 -150 -3\n220 0 -3\n160 70 -3\n60 70 -3\n\"\"\"\n";

const WORM: &str = "model = \"worm\"\nbody = \"spine\"\nidle = \"calm\"\nradius = 0.3\nheight = 1\n";
const PIT: &str = "[[entity]]\nname = \"pit\"\npos = [20, -3.5, 0]\n\
                   collider = { shape = \"box\", size = [3, 0.5, 3] }\n\
                   [[entity]]\nname = \"diver\"\ncharacter = \"worm\"\npos = [-20, 0, 0]\n";
const LANE: &str = "width = 12\nverge = \"grass\"\ncolumns = \"x z y\"\npoints = \"\"\"\n0 0 0.03\n0 -150 0.03\n\
                    60 -220 0.03\n160 -220 0.03\n220 -150 0.03\n220 0 0.03\n160 70 0.03\n60 70 0.03\n\"\"\"\n";

fn world(name: &str, scene: &str) -> (Assets, Game) {
    let scene = format!("preload = [\"gt\"]\n{scene}");
    let files = [
        ("scenes/s.toml", &scene[..]),
        ("scripts/s.luau", ""),
        ("tracks/below.toml", BELOW),
        ("tracks/lane.toml", LANE),
        ("characters/worm.toml", WORM),
    ];
    let a = game(name, &files);
    Height::save(&place(name).join("games/t/zero.hgt"), 65, -256.0, 8.0, &[0.0; 65 * 65]).unwrap();
    let g = Game::new(&a, "s", Default::default()).unwrap();
    (a, g)
}
fn car<T>(g: &Game, f: impl Fn(&Vehicle) -> T) -> T {
    g.world.borrow().garage.as_ref().unwrap().cars.values().map(f).next().unwrap()
}
fn spawn(g: &mut Game, at: &str) {
    g.eval(&format!("car = world:spawn({{ car = 'gt', {at} }})")).unwrap();
}
fn touching(g: &Game) -> usize {
    car(g, |v| v.car.out.wheels.iter().filter(|w| w.touching).count())
}

#[test]
fn a_car_drives_on_flat_ground_as_on_a_height_map_of_zeros() {
    let drive = |name: &str, scene: &str| {
        let (a, mut g) = world(name, scene);
        assert_eq!(g.world.borrow().height.is_none(), name == "without");
        spawn(&mut g, "pos = v3(0, 0.3, 0)");
        run(&mut g, &a, 90);
        assert_eq!(touching(&g), 4, "{name}");
        let y = car(&g, |v| v.car.origin().y);
        assert!(y.abs() < 0.1, "{name}: the car stands at {y} m");
        g.eval("car.car:place(v3(0, 0, 0), 30, 15) car.car.steer = 0.3").unwrap();
        let mut way = vec![];
        for _ in 0..120 {
            run(&mut g, &a, 1);
            way.push(car(&g, |v| v.car.s.pos.as_vec3()));
        }
        assert!(way[0].distance(way[119]) > 10.0, "{name}: {} m", way[0].distance(way[119]));
        way
    };
    let (flat, map) = (drive("without", "height = \"\"\n"), drive("zeros", "height = \"zero.hgt\"\n"));
    let apart = flat.iter().zip(&map).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
    assert!(apart < 1e-3, "{apart} m apart");
}

#[test]
fn the_body_of_a_car_lies_on_flat_ground() {
    let (a, mut g) = world("roof", "height = \"\"\n");
    spawn(&mut g, "pos = v3(0, 2.4, 0), rot = { 0, 0, 180 }");
    let (mut scraped, mut lowest) = (false, f32::MAX);
    for _ in 0..240 {
        run(&mut g, &a, 1);
        scraped |= car(&g, |v| v.car.out.scrape.is_some());
        lowest = lowest.min(car(&g, |v| v.car.s.pos.y as f32));
    }
    assert!(scraped && lowest > 0.05, "scraped: {scraped}, lowest point of its middle: {lowest} m");
}

#[test]
fn a_plate_at_the_height_of_the_flat_ground_keeps_the_wheels() {
    let (a, mut g) = world("plate", &format!("height = \"\"\n{PLATE}"));
    let plate: u32 = g.eval("return world:find('plate').id").unwrap().parse().unwrap();
    spawn(&mut g, "pos = v3(0, 0.05, 0)");
    run(&mut g, &a, 60);
    g.eval("car.car:place(v3(0, 0, 0), 20, 20)").unwrap();
    run(&mut g, &a, 30);
    for k in 0..120 {
        run(&mut g, &a, 1);
        let on = car(&g, |v| v.car.out.wheels.map(|w| (w.touching, w.who)));
        assert!(on.iter().all(|w| !w.0 || w.1 == plate), "step {k}: {on:?}, the plate is {plate}");
    }
    assert!(touching(&g) > 0);
}

#[test]
fn a_car_falls_where_there_is_no_ground() {
    let (a, mut g) = world("nothing", "height = \"none\"\n");
    spawn(&mut g, "pos = v3(0, 0.3, 0)");
    run(&mut g, &a, 60);
    let y = car(&g, |v| v.car.origin().y);
    assert!(y < -3.0, "{y} m");
}

#[test]
fn a_track_below_the_flat_ground_catches_the_car_that_jumps() {
    let (a, mut g) = world("below", "height = \"\"\ntrack = \"below\"\n");
    spawn(&mut g, "pos = world:track_at(75) + v3(0, 4, 0)");
    run(&mut g, &a, 120);
    let y = car(&g, |v| v.car.origin().y);
    assert!((y + 3.0).abs() < 0.2, "{y} m instead of -3");
    assert_eq!(touching(&g), 4);
}

#[test]
fn a_car_beside_the_road_stands_on_the_meadow_and_not_below_it() {
    for (name, side) in [("verge_left", -1.0), ("verge_right", 1.0)] {
        let (a, mut g) = world(name, "height = \"\"\ntrack = \"lane\"\n");
        spawn(&mut g, &format!("pos = world:track_at(75, {}) + v3(0, 0.3, 0)", side * 7.6));
        run(&mut g, &a, 90);
        let on = car(&g, |v| v.car.out.wheels.map(|w| (w.touching, w.at.y, w.surface)));
        assert!(on.iter().all(|w| w.0 && (-0.004..0.04).contains(&w.1)), "{name}: {on:?}");
        let grass = g.world.borrow().garage.as_ref().unwrap().surfaces.find("grass").unwrap();
        assert!(on.iter().any(|w| w.2 == grass), "{name}: {on:?}, grass is {grass}");
    }
}

#[test]
fn a_shot_meets_flat_ground_but_goes_into_a_pit_and_to_a_diver() {
    let struck = |name: &str, height: &str, before: &str, from: &str, dir: &str| {
        let (a, mut g) = world(name, &format!("height = \"{height}\"\n{PIT}"));
        run(&mut g, &a, 3);
        g.eval(&format!(
            "{before}\nlocal h = world:shoot({{ from = {from}, dir = {dir}, range = 60 }})[1]\n\
             return h and string.format('%s %.2f', h.entity and h.entity.name or 'ground', h.pos.y) or 'nothing'"
        ))
        .unwrap()
    };
    let down = "v3(0, -1, 0)";
    assert_eq!(struck("shot", "", "", "v3(0, 2, 0)", down), "ground 0.00");
    assert_eq!(struck("shot_none", "none", "", "v3(0, 2, 0)", down), "nothing");
    assert_eq!(struck("shot_pit", "", "", "v3(20, 2, 0)", down), "pit -3.00");
    assert_eq!(struck("shot_up", "", "", "v3(0, -2, 0)", "v3(0, 1, 0)"), "nothing");
    let dives = "world:find('diver').pos = v3(0, -6, 0)";
    assert_ne!(struck("shot_diver", "", dives, "v3(0, 2, 0)", down), "ground 0.00");
}
