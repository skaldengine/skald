#[allow(dead_code)]
mod support;

use skald_asset::{RawMesh, Vertex, pack_normal};
use skald_core::{assets::Assets, script::Game};
use support::{frame, game, place, run};

const GAME: &str = "title = \"t\"\nstart = \"s\"\nload = \"scene\"\n[packages]\ncars = \"0.1\"\n";
const FLOOR: &str = "[[entity]]\npos = [0, -0.5, 0]\ncollider = { shape = \"box\", size = [40, 0.5, 40] }\n";
const RACE: &str =
    "function start() if store.mine then car = world:spawn({ car = store.mine, pos = v3(0, 1, 0) }) end end";
const MODELS: [&str; 4] = ["red_shell", "red_rim", "blue_shell", "blue_rim"];

fn car(color: &str) -> String {
    let wheel = format!("wheel = \"{color}_rim\"");
    format!("preset = \"gt\"\nmodel = \"{color}_shell\"\n[front]\n{wheel}\n[rear]\n{wheel}\n")
}
fn plate() -> RawMesh {
    let corner =
        |x: f32, z: f32| Vertex { pos: [x, 0.2, z], normal: pack_normal([0.0, 1.0, 0.0].into()), ..Default::default() };
    RawMesh {
        materials: vec!["paint".into()],
        vertices: vec![corner(-0.3, -0.3), corner(-0.3, 0.3), corner(0.3, 0.3), corner(0.3, -0.3)],
        indices: vec![0, 1, 2, 0, 2, 3],
        tri_material: vec![0, 0],
        ..Default::default()
    }
}
fn garage(name: &str, begin: &str) -> Assets {
    let a = game(
        name,
        &[
            ("game.toml", GAME),
            ("materials.toml", "[paint]\nspecial = \"paint\"\n"),
            ("scenes/s.toml", FLOOR),
            ("scenes/ring.toml", FLOOR),
            ("scripts/s.luau", begin),
            ("scripts/ring.luau", RACE),
            ("cars/red.toml", &car("red")),
            ("cars/blue.toml", &car("blue")),
        ],
    );
    let models = place(name).join("games/t/models");
    std::fs::create_dir_all(&models).unwrap();
    MODELS.iter().for_each(|m| plate().save(&models.join(format!("{m}.skraw"))).unwrap());
    a
}
fn brought(g: &Game) -> Vec<String> {
    g.world.borrow().scene.brought.clone()
}
fn held(a: &Assets, scene: &str, more: &[String]) -> Vec<String> {
    let n = a.needs_for(scene, more).unwrap().models;
    n.into_iter().filter(|m| MODELS.contains(&&m[..])).collect()
}

#[test]
fn a_car_named_with_the_change_of_scene_comes_whole_and_goes_with_the_scene() {
    let a = garage("brought_cut", "");
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    g.eval("store.mine = 'red' world:load('ring', { preload = { 'red' } })").unwrap();
    run(&mut g, &a, 3);
    assert_eq!(g.eval("return world.scene, car.model").unwrap(), "ring red_shell");
    let id = g.world.borrow().entities.iter().filter(|e| e.model == "red_rim").count();
    assert_eq!(id, 4, "the wheels of the car are missing");
    let why = g.eval("world:spawn({ car = 'blue' })").unwrap_err();
    assert!(format!("{why:#}").contains("car 'blue' is not loaded"), "{why:#}");
    assert_eq!(held(&a, "ring", &brought(&g)), ["red_rim", "red_shell"]);
    assert!(held(&a, "ring", &[]).is_empty());

    let store = g.world.borrow().store.clone();
    let mut g = g.again(&a, "ring", store).unwrap();
    run(&mut g, &a, 3);
    assert_eq!(g.eval("return car.model").unwrap(), "red_shell");
    assert_eq!(brought(&g), ["red"]);

    g.eval("world:load('s')").unwrap();
    run(&mut g, &a, 3);
    assert_eq!(g.eval("return world.scene").unwrap(), "s");
    assert!(brought(&g).is_empty() && !g.world.borrow().store.contains_key("_preload"));
}

#[test]
fn a_prepared_scene_keeps_what_it_was_told() {
    let a = garage("brought_prepared", "world:prepare('ring', { preload = { 'red' } })");
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 3);
    assert_eq!((g.preparing(), g.preparing_with()), (Some("ring"), &["red".to_string()][..]));
    g.eval("store.mine = 'red' world:load('ring')").unwrap();
    run(&mut g, &a, 3);
    assert_eq!(g.eval("return car.model").unwrap(), "red_shell");
    assert_eq!(brought(&g), ["red"]);
    g.eval("world:prepare('ring', { preload = { 'red' } })").unwrap();
    run(&mut g, &a, 2);
    g.eval("store.mine = 'blue' world:load('ring', { preload = { 'blue' } })").unwrap();
    run(&mut g, &a, 3);
    assert_eq!(g.eval("return car.model").unwrap(), "blue_shell");
    assert_eq!(held(&a, "ring", &brought(&g)), ["blue_rim", "blue_shell"]);
}

#[test]
fn a_wrong_name_or_option_is_told_and_the_old_scene_goes_on() {
    let a = garage("brought_wrong", "");
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    g.eval("world:load('ring', { preload = { 'red', 'purple' } })").unwrap();
    let why = g.tick(&a, frame(), [1920, 1080]).err().map(|e| format!("{e:#}")).unwrap_or_default();
    assert!(why.contains("preload: 'purple' is neither"), "{why}");
    run(&mut g, &a, 2);
    assert_eq!(g.eval("return world.scene").unwrap(), "s");
    for wrong in ["{}", "{ data = { x = 1 } }", "{ preload = { 'red' }, carry = { 'x' } }"] {
        let why = g.eval(&format!("world:load('ring', {wrong})")).unwrap_err();
        assert!(format!("{why:#}").contains("without shift only preload"), "{wrong}: {why:#}");
    }
}

#[test]
fn a_finished_game_brings_every_car_a_script_may_ask_for() {
    let a = garage("brought_built", "");
    assert!(a.needs(None).unwrap().models.is_empty());
    let a = garage("brought_built", "function go(cars) world:load('ring', { preload = cars }) end");
    let all = a.needs(None).unwrap().models;
    assert!(MODELS.iter().all(|m| all.contains(*m)), "{all:?}");
}
