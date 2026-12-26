mod support;

use glam::Vec3;
use skald_asset::{RawMesh, Vertex, pack_normal};
use skald_core::{assets::Assets, script::Game};
use support::{game, run};

const RING: &str = r#"
width = 12
points = """
0 0
0 -150
60 -220
160 -220
220 -150
220 0
160 70
60 70
"""
"#;
const ROAD: &str = r#"
track = "ring"
preload = ["gt"]
[[entity]]
pos = [0, -0.5, 0]
collider = { shape = "box", size = [400, 0.5, 400] }
[[entity]]
name = "folder"
[[entity]]
name = "gt"
car = "gt"
pos = [0, 0.05, 0]
"#;
const HOOK: &str = r#"
[[entity]]
name = "beam"
pos = [-30, 6, 0]
collider = { shape = "box", size = [0.5, 0.5, 0.5] }
[[entity]]
name = "shelf"
pos = [-30, 2.1, 0]
collider = { shape = "box", size = [1, 0.1, 1] }
[[entity]]
name = "lamp"
pos = [-30, 3, 0]
mass = 5
collider = { shape = "box", size = [0.2, 0.2, 0.2] }
[[joint]]
name = "hook"
kind = "rope"
a = "lamp"
b = "beam"
to = [0, -0.5, 0]
length = 2.5
"#;
const FLAT: &str = r#"
[canvas]
[[entity]]
name = "floor"
pos = [0, -1, 0]
body = { size = [12, 1] }
[[entity]]
name = "hero"
body = { kind = "mover", size = [0.6, 1] }
[[entity]]
name = "coin"
body = { kind = "trigger", size = [0.6, 0.6] }
[[entity]]
name = "box"
pos = [3, 6, 0]
body = { kind = "loose" }
"#;
const FLAG: &str = "[[cloth]]\nname = \"flag\"\nmodel = \"flag\"\npos = [0, 6, 0]\nwind = 0\n\
                    [[cloth.pin]]\nedge = \"top\"\n";

fn open(name: &str, scene: &str, script: &str) -> (Assets, Game) {
    let a = game(name, &[("scenes/s.toml", scene), ("scripts/s.luau", script), ("tracks/ring.toml", RING)]);
    let g = Game::new(&a, "s", Default::default()).unwrap();
    (a, g)
}
fn switch(g: &Game, name: &str, on: bool) {
    let mut w = g.world.borrow_mut();
    let id = w.find(name).unwrap();
    w.activate(id, on).unwrap();
}
fn pos(g: &Game, name: &str) -> Vec3 {
    let w = g.world.borrow();
    w.get(w.find(name).unwrap()).unwrap().pos
}
fn solid(g: &Game, name: &str) -> bool {
    let (at, w) = (pos(g, name), g.world.borrow());
    w.phys.ray(at + Vec3::Y * 9.0, Vec3::NEG_Y, 20.0, None).is_some_and(|h| Some(h.entity) == w.find(name))
}
fn flag() -> RawMesh {
    let mut m = RawMesh { materials: vec!["silk".into()], ..Default::default() };
    for (y, x) in (0..6).flat_map(|y| (0..6).map(move |x| (y as f32, x as f32))) {
        let pos = [x * 0.2, -y * 0.2, 0.0];
        m.vertices.push(Vertex { pos, normal: pack_normal(Vec3::Z), ..Default::default() });
    }
    for (y, x) in (0..5).flat_map(|y| (0..5).map(move |x| (y, x))) {
        let i = y * 6 + x;
        m.indices.extend([i, i + 6, i + 7, i, i + 7, i + 1]);
        m.tri_material.extend([0, 0]);
    }
    m
}

#[test]
fn a_car_that_is_switched_off_is_parked_and_drives_on_from_there() {
    let (a, mut g) = open("off_car", ROAD, "");
    let id = g.world.borrow().find("gt").unwrap();
    let folder = g.world.borrow().find("folder").unwrap();
    let wheels = |g: &Game| -> Vec<(bool, Vec3)> {
        let w = g.world.borrow();
        let all: Vec<u32> = w.car(id).unwrap().things().filter(|t| *t > 0).collect();
        all.iter().filter_map(|t| w.get(*t)).map(|e| (e.visible, e.pos)).collect()
    };
    run(&mut g, &a, 5);
    g.eval("c = world:find('gt').car; c.throttle = 0.6").unwrap();
    run(&mut g, &a, 90);
    assert!(pos(&g, "gt").z < -1.0 && solid(&g, "gt"), "it stands at {}", pos(&g, "gt"));
    let shown = wheels(&g).iter().filter(|w| w.0).count();
    for below in [None, Some(folder)] {
        g.world.borrow_mut().hang_in_place(id, below).unwrap();
        run(&mut g, &a, 2);
        let name = if below.is_some() { "folder" } else { "gt" };
        switch(&g, name, false);
        let there = pos(&g, "gt");
        run(&mut g, &a, 60);
        assert_eq!(pos(&g, "gt"), there);
        assert!(!solid(&g, "gt") && wheels(&g).iter().all(|w| !w.0));
        assert_eq!(g.eval("return math.abs(c.kmh) < 0.01, #c.wheels").unwrap(), "true 4");
        switch(&g, name, true);
        run(&mut g, &a, 1);
        let now = pos(&g, "gt");
        assert!(now.distance(there) < 0.3 && solid(&g, "gt"), "it jumps from {there} to {now}");
        assert_eq!(wheels(&g).iter().filter(|w| w.0).count(), shown);
        g.eval("c.throttle = 0.6").unwrap();
        run(&mut g, &a, 90);
        let now = pos(&g, "gt");
        assert!(now.distance(there) > 1.0, "it does not drive on from {there}");
        assert!(wheels(&g).iter().filter(|w| w.0).all(|w| w.1.distance(now) < 5.0));
    }
    let before = pos(&g, "gt");
    g.world.borrow_mut().get_mut(folder).unwrap().pos = Vec3::X * 50.0;
    run(&mut g, &a, 2);
    assert!(pos(&g, "gt").distance(before) < 5.0, "the folder drags it to {}", pos(&g, "gt"));
}
#[test]
fn a_parked_car_goes_back_into_the_race_and_can_be_removed() {
    let (a, mut g) = open("off_car_back", ROAD, "");
    let id = g.world.borrow().find("gt").unwrap();
    run(&mut g, &a, 5);
    g.world.borrow_mut().begin_round();
    let kept = g.world.borrow().keep();
    switch(&g, "gt", false);
    run(&mut g, &a, 5);
    let parked = g.world.borrow().keep();
    g.world.borrow_mut().go_back(&kept);
    let speed = |g: &mut Game| {
        g.eval("world:find('gt').car.throttle = 0.6").unwrap();
        run(g, &a, 60);
        g.eval("return world:find('gt').car.kmh").unwrap().parse::<f32>().unwrap()
    };
    let first = speed(&mut g);
    assert!(first > 3.0, "it drives only {first} km/h");
    g.world.borrow_mut().go_back(&parked);
    assert_eq!(speed(&mut g), 0.0);
    g.world.borrow_mut().remove(id);
    run(&mut g, &a, 2);
    assert!(g.world.borrow().car(id).is_none());
}
#[test]
fn a_parked_car_in_a_folder_and_a_resting_rope_come_back_from_a_save_and_from_going_back() {
    let (a, mut g) = open("off_saved", &format!("{ROAD}{HOOK}"), "");
    run(&mut g, &a, 5);
    g.eval("world:find('gt').car.throttle = 0.6").unwrap();
    run(&mut g, &a, 90);
    {
        let mut w = g.world.borrow_mut();
        let folder = w.find("folder");
        for name in ["gt", "beam"] {
            let id = w.find(name).unwrap();
            w.hang_in_place(id, folder).unwrap();
        }
    }
    switch(&g, "folder", false);
    let rope = |g: &Game| g.world.borrow().phys.find_joint("hook").unwrap();
    let hook = rope(&g);
    assert!(g.world.borrow_mut().phys.set_joint_length(hook, 3.0));
    run(&mut g, &a, 60);
    let places = |g: &Game| ["gt", "lamp"].map(|n| pos(g, n));
    let there = places(&g);
    assert!(there[0].z < -0.5 && (there[1].y - 2.4).abs() < 0.03, "they are at {there:?}");
    let waits = |g: &Game| {
        let (now, hook) = (places(g), rope(g));
        assert!((0..2).all(|k| now[k].distance(there[k]) < 0.02), "they were at {there:?} and are at {now:?}");
        let w = g.world.borrow();
        assert_eq!((w.phys.joint_ends(hook), w.phys.joint_length(hook)), (None, Some(3.0)));
        drop(w);
        assert!(!solid(g, "gt"));
    };
    waits(&g);
    let store = g.world.borrow_mut().kept(true);
    g = Game::new(&a, "s", store).unwrap();
    waits(&g);
    run(&mut g, &a, 30);
    waits(&g);
    g.world.borrow_mut().begin_round();
    let kept = g.world.borrow().keep();
    for _ in 0..2 {
        switch(&g, "folder", true);
        run(&mut g, &a, 120);
        let [car, lamp] = places(&g);
        assert!((lamp.y - 2.5).abs() < 0.04, "the lamp hangs at {lamp}");
        assert!(solid(&g, "gt") && car.distance(there[0]) < 1.0, "the car went from {} to {car}", there[0]);
        g.world.borrow_mut().go_back(&kept);
        waits(&g);
    }
}
#[test]
fn what_is_switched_off_in_a_flat_scene_neither_falls_nor_carries_nor_reports() {
    let (a, mut g) = open("off_flat", FLAT, "touches = 0 on('touch', function() touches += 1 end)");
    switch(&g, "coin", false);
    switch(&g, "box", false);
    let there = pos(&g, "box");
    run(&mut g, &a, 30);
    assert_eq!((pos(&g, "box"), g.eval("return touches").unwrap()), (there, "0".into()));
    switch(&g, "coin", true);
    g.eval("world:find('box'):collider(false)").unwrap();
    switch(&g, "box", true);
    run(&mut g, &a, 20);
    assert_eq!((pos(&g, "box"), g.eval("return touches").unwrap()), (there, "1".into()));
    switch(&g, "box", false);
    g.eval("world:find('box'):collider(true)").unwrap();
    run(&mut g, &a, 20);
    assert_eq!(pos(&g, "box"), there);
    switch(&g, "box", true);
    run(&mut g, &a, 20);
    assert!(pos(&g, "box").y < there.y - 0.5, "the box hangs at {}", pos(&g, "box"));
    let stood = pos(&g, "hero").y;
    switch(&g, "floor", false);
    run(&mut g, &a, 20);
    assert!(pos(&g, "hero").y < stood - 0.5, "the hero stands on nothing at {}", pos(&g, "hero"));
    switch(&g, "hero", false);
    let there = pos(&g, "hero");
    run(&mut g, &a, 20);
    assert_eq!(pos(&g, "hero"), there);
}
#[test]
fn a_cloth_that_is_switched_off_stays_as_it_hangs() {
    let files = [
        ("scenes/s.toml", FLAG),
        ("scripts/s.luau", ""),
        ("fabrics.toml", "[flag]\nspacing = 0.2\n"),
        ("models/.keep", ""),
        ("materials.toml", "[silk]\na = { set = \"\", tint = [0.8, 0.7, 0.6], metal = 0 }\n"),
    ];
    let mut a = game("off_cloth", &files);
    flag().save(&a.game.join("models/flag.skraw")).unwrap();
    a.load_infos(&["flag".to_string()].into()).unwrap();
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let points = |g: &Game| g.world.borrow().cloths.list.values().next().unwrap().p.clone();
    let cut = "return select(2, world:slash(v3(-0.5, 5.5, 0), v3(1.5, 5.5, 0), 0.15))";
    run(&mut g, &a, 2);
    switch(&g, "flag", false);
    let there = points(&g);
    g.eval("world:blast{ pos = v3(0.5, 5.5, 1), power = 900, radius = 4 }").unwrap();
    assert_eq!(g.eval(cut).unwrap(), "0");
    run(&mut g, &a, 30);
    assert_eq!(points(&g), there);
    switch(&g, "flag", true);
    assert_ne!(g.eval(cut).unwrap(), "0");
    run(&mut g, &a, 30);
    let low = |all: &[Vec3]| all.iter().map(|p| p.y).fold(f32::MAX, f32::min);
    assert!(low(&points(&g)) < low(&there) - 0.3, "what was cut off hangs at {}", low(&points(&g)));
}
