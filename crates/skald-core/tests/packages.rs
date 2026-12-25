#[allow(dead_code)]
mod support;

use skald_core::{
    assets::Assets,
    script::{Game, aliases},
};
use support::{game, run};

const GAME: &str = "title = \"t\"\nstart = \"lamps\"\n[packages]\nlamps = \"1\"\nempty = \"1\"\n";
const FILES: [(&str, &str); 8] = [
    ("game.toml", GAME),
    ("scenes/lamps.toml", ""),
    ("scripts/lamps.luau", "function own() return \"scene\" end\nreturn \"scene\""),
    ("packages/lamps/package.toml", "name = \"lamps\"\nversion = \"1.0.0\"\n"),
    ("packages/lamps/scripts/init.luau", "return { night = require(\"@lamps/night\") }"),
    ("packages/lamps/scripts/night.luau", "return { \"night\" }"),
    ("packages/empty/package.toml", "name = \"empty\"\nversion = \"1.0.0\"\n"),
    ("packages/empty/scripts/other.luau", "return 1"),
];

fn play(name: &str, more: &[(&str, &str)]) -> (Assets, Game) {
    let files: Vec<_> = FILES.iter().chain(more).copied().collect();
    let a = game(name, &files);
    let mut g = Game::new(&a, "lamps", Default::default()).unwrap();
    run(&mut g, &a, 1);
    (a, g)
}
fn says(g: &mut Game, code: &str) -> String {
    g.eval(code).unwrap_err().to_string()
}

#[test]
fn a_package_is_required_by_its_name() {
    let (_, mut g) = play("package_name", &[]);
    assert_eq!(g.eval("return require('@lamps').night[1]").unwrap(), "night");
    assert_eq!(g.eval("return require('@lamps/night') == require('lamps/night')").unwrap(), "true");
    assert_eq!(g.eval("return require('@lamps').night == require('lamps/night')").unwrap(), "true");
    assert_eq!(g.eval("return require('@lamps') == require('@lamps/init')").unwrap(), "true");
    assert_eq!(g.eval("return require('@empty/other')").unwrap(), "1");
}
#[test]
fn the_engine_is_a_name_as_well() {
    let (_, mut g) = play("package_engine", &[]);
    assert_eq!(g.eval("return require('@skald/grid') == require('skald/grid')").unwrap(), "true");
    let e = says(&mut g, "return require('@skald')");
    assert!(e.contains("\"@skald/menu\""), "{e}");
    let e = says(&mut g, "return require('@skald/nothing')");
    assert!(e.contains("require(\"@skald/nothing\")") && e.contains("skald/grid"), "{e}");
}
#[test]
fn a_scene_may_have_the_name_of_a_package() {
    let (_, mut g) = play("package_scene", &[]);
    assert_eq!(g.eval("return own()").unwrap(), "scene");
    assert_eq!(g.eval("return require('lamps')").unwrap(), "scene");
    assert_eq!(g.eval("return require('@lamps').night[1]").unwrap(), "night");
}
#[test]
fn a_game_replaces_a_script_of_a_package() {
    let (_, mut g) = play("package_own", &[("scripts/lamps/night.luau", "return { \"day\" }")]);
    assert_eq!(g.eval("return require('@lamps').night[1]").unwrap(), "day");
}
#[test]
fn what_is_missing_is_named() {
    let (_, mut g) = play("package_missing", &[]);
    for code in ["return require('@racing')", "return require('@racing/hud')"] {
        let e = says(&mut g, code);
        assert!(e.contains("'racing'") && e.contains("skald package add racing"), "{e}");
    }
    let e = says(&mut g, "return require('@empty')");
    assert!(e.contains("the package 'empty' has no scripts/init.luau"), "{e}");
    let e = says(&mut g, "return require('@lamps/day')");
    assert!(e.contains("the package 'lamps' has no scripts/day.luau"), "{e}");
    let e = says(&mut g, "return require('@lamps/../../../game')");
    assert!(e.contains("does not name a file of the game"), "{e}");
}
#[test]
fn the_editor_learns_where_the_names_lead() {
    let (a, _) = play("package_alias", &[]);
    let v: serde_json::Value = serde_json::from_str(&aliases(&a.packs)).unwrap();
    assert_eq!(v["aliases"]["lamps"], "./packages/lamps/scripts");
    assert_eq!(v["aliases"].as_object().unwrap().len(), 2);
}

#[test]
fn a_door_counts_keys_without_items() {
    let scene = "[[entity]]\nname = \"hero\"\nmodel = \"worm\"\npos = [0, 0, 0]\n\
                 [[entity]]\nname = \"key\"\nmodel = \"worm\"\npos = [0, 0, 0]\n\
                 parts.pickup = { item = \"iron\", count = 2 }\n\
                 [[entity]]\nname = \"gate\"\nmodel = \"worm\"\npos = [9, 0, 0]\nparts.door = { key = \"iron\" }\n";
    let try_it = "local d = require('skald/parts').of('gate', 'door') d:touch(world:find('hero')) return d.on";
    let a = game("carry_bare", &[("scenes/s.toml", scene), ("scripts/s.luau", "")]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    assert_eq!(g.eval(try_it).unwrap(), "false");
    run(&mut g, &a, 3);
    assert_eq!(g.eval("return store.carried.iron, world:find('key') == nil").unwrap(), "2 true");
    assert_eq!(g.eval(try_it).unwrap(), "true");
}
#[test]
fn a_door_asks_the_bag_when_the_game_has_items() {
    let scene = "[[entity]]\nname = \"gate\"\nmodel = \"worm\"\npos = [9, 0, 0]\nparts.door = { key = \"iron\" }\n";
    let items = "[iron]\nname = \"Iron key\"\nstack = 1\n";
    let a = game("carry_bag", &[("scenes/s.toml", scene), ("scripts/s.luau", ""), ("items.toml", items)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let try_it = "local d = require('skald/parts').of('gate', 'door') d:touch() return d.on";
    assert_eq!(g.eval(try_it).unwrap(), "false");
    assert_eq!(g.eval("return require('skald/carry').give(nil, 'iron', 3)").unwrap(), "1");
    assert_eq!(g.eval("return require('skald/bag').count('iron'), store.carried == nil").unwrap(), "1 true");
    assert_eq!(g.eval(try_it).unwrap(), "true");
}
