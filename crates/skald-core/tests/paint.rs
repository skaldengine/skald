#[allow(dead_code)]
mod support;

use skald_asset::MeshInfo;
use skald_core::{assets::Assets, script::Game};
use std::sync::Arc;
use support::{game, run};

const CAR: &str = "preset = \"gt\"\nmodel = \"shell\"\npaint = { lack = \"red\", gone = \"red\" }\n\
                   [front]\nwheel = \"rim\"\n[rear]\nwheel = \"rim\"\n";

fn yard(name: &str) -> (Assets, Game) {
    let files = [
        ("scenes/s.toml", "preload = [\"own\"]\n"),
        ("scripts/s.luau", "function add(paint) return world:spawn({ car = 'own', paint = paint }) end"),
        ("cars/own.toml", CAR),
        ("materials.toml", "[red]\nspecial = \"paint\"\n[blue]\nspecial = \"paint\"\n[chrome]\nspecial = \"paint\"\n"),
    ];
    let mut a = game(name, &files);
    for (model, all) in [("shell", &["lack", "glass"][..]), ("rim", &["alloy"])] {
        let materials = all.iter().map(|m| m.to_string()).collect();
        a.models.insert(model.into(), Arc::new(MeshInfo { materials, ..Default::default() }));
    }
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 1);
    (a, g)
}
fn wears(g: &Game, model: &str) -> Vec<(String, String)> {
    let w = g.world.borrow();
    let e = w.entities.iter().find(|e| e.model == model).unwrap();
    e.paint.iter().flat_map(|p| p.iter()).map(|(k, v)| (k.clone(), v.clone())).collect()
}
fn wrong(g: &mut Game, code: &str) -> String {
    format!("{:#}", g.eval(code).expect_err(code))
}

#[test]
fn every_call_of_paint_replaces_the_whole_list() {
    let (_, mut g) = yard("paint_list");
    g.eval("thing = world:spawn({ model = 'shell' }) thing:paint({ lack = 'red' }) thing:paint({ glass = 'blue' })")
        .unwrap();
    assert_eq!(wears(&g, "shell"), [("glass".to_string(), "blue".to_string())]);
    let why = wrong(&mut g, "thing:paint({ lac = 'red' })");
    assert!(why.contains("has no material 'lac'") && why.contains("[\"lack\", \"glass\"]"), "{why}");
    assert_eq!(wears(&g, "shell"), [("glass".to_string(), "blue".to_string())]);
}

#[test]
fn a_car_says_which_materials_it_has() {
    let (_, mut g) = yard("paint_car");
    let why = wrong(&mut g, "add({ lac = 'blue' })");
    assert!(why.contains("car 'own' has no material 'lac'"), "{why}");
    assert!(why.contains("{\"alloy\", \"glass\", \"lack\"}"), "{why}");
    let why = wrong(&mut g, "add({ lack = 'pink' })");
    assert!(why.contains("material 'pink' is missing"), "{why}");
    g.eval("add({ lack = 'blue', alloy = 'chrome' })").unwrap();
    assert_eq!(wears(&g, "rim"), [("alloy".to_string(), "chrome".to_string())]);
    assert!(wears(&g, "shell").contains(&("lack".to_string(), "blue".to_string())));
    g.eval("add({ gone = 'red' })").unwrap();
}
