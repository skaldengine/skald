#[allow(dead_code)]
mod support;

use glam::{Vec3, Vec3Swizzles};
use skald_asset::{RawMesh, Vertex, pack_normal};
use skald_core::{
    assets::Assets,
    effects::Library,
    script::{Game, aliases},
};
use support::{game, run};

const GAME: &str = "title = \"t\"\nstart = \"lamps\"\n[packages]\nlamps = \"1\"\nempty = \"1\"\n";
const REPLACES: &str = "title = \"t\"\nstart = \"lamps\"\n[packages]\nlamps = \"1\"\nempty = \"1\"\n\
                        [replaces]\n\"words/status\" = \"lamps\"\n\"parts/door\" = \"lamps\"\n\
                        \"effects/confetti\" = \"lamps\"\n";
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
    assert_eq!(v["aliases"]["skald"], "./cache/types/skald");
    assert_eq!(v["aliases"]["game"], "./scripts");
    assert_eq!(v["aliases"].as_object().unwrap().len(), 4);
    assert_eq!(v["languageMode"], "nonstrict");
}

const WORDS: &str = "return { words = { glow = \"@lamps/glow\", status = \"@lamps/glow\" }, soft = { \"glow\" } }";
const GLOW: &str =
    "local logic = require(\"skald/logic\")\nlogic.add(\"glow\", 7)\nlogic.add(\"status\", 8)\nreturn {}";

#[test]
fn a_package_brings_words_for_texts() {
    let more = [
        ("game.toml", REPLACES),
        ("packages/lamps/scripts/words.luau", WORDS),
        ("packages/lamps/scripts/glow.luau", GLOW),
    ];
    let (_, mut g) = play("package_words", &more);
    assert_eq!(g.eval("return require('skald/logic').knows('glow')").unwrap(), "true");
    assert_eq!(g.eval("return require('skald/logic').knows('gloom')").unwrap(), "false");
    assert_eq!(g.eval("return require('skald/logic').value('glow + 1')").unwrap(), "8");
    assert_eq!(g.eval("return require('skald/logic').value('status')").unwrap(), "8");
}
#[test]
fn a_fact_of_the_game_goes_before_a_soft_word() {
    let facts = ("facts.toml", "glow = 3\n");
    let more = [
        ("game.toml", REPLACES),
        facts,
        ("packages/lamps/scripts/words.luau", WORDS),
        ("packages/lamps/scripts/glow.luau", GLOW),
    ];
    let (_, mut g) = play("package_soft", &more);
    assert_eq!(g.eval("require('@lamps/glow') return require('skald/logic').value('glow')").unwrap(), "3");
}
#[test]
fn two_packages_with_the_same_word_are_named() {
    let more = [
        ("game.toml", REPLACES),
        ("packages/lamps/scripts/words.luau", WORDS),
        ("packages/empty/scripts/words.luau", "return { words = { glow = \"@empty/glow\" } }"),
    ];
    let (_, mut g) = play("package_words_twice", &more);
    let e = says(&mut g, "return require('skald/logic').knows('nothing')");
    assert!(e.contains("lamps/words.luau") && e.contains("empty/words.luau") && e.contains("both bring"), "{e}");
}
#[test]
fn a_package_replaces_what_the_engine_has_only_if_the_game_says_so() {
    let words = [("packages/lamps/scripts/words.luau", WORDS), ("packages/lamps/scripts/glow.luau", GLOW)];
    let (_, mut g) = play("package_words_replace", &words);
    let e = says(&mut g, "return require('skald/logic').knows('glow')");
    assert!(e.contains("the package 'lamps' and the engine both have the word 'status'"), "{e}");

    let door = ("packages/lamps/parts/door.luau", "return { keys = {} }");
    let confetti = ("packages/lamps/effects/confetti.toml", "range = 3\n[light]\npower = 1\nrange = 2\n");
    for (file, what) in [(door, "part 'door'"), (confetti, "effect 'confetti'")] {
        let files: Vec<_> = FILES.iter().copied().chain([file]).collect();
        let a = game("package_replace", &files);
        let e = Game::new(&a, "lamps", Default::default()).err().map(|e| format!("{e:#}")).unwrap_or_default();
        assert!(e.contains(&format!("the package 'lamps' and the engine both have the {what}")), "{what}: {e}");
    }
    let (a, mut g) = play("package_replaces", &[("game.toml", REPLACES), door, confetti]);
    assert_eq!(Library::load(&a).unwrap().get("confetti").unwrap().range, 3.0);
    assert_eq!(g.eval("return _parts().door").unwrap(), "lamps/parts/door");
}
#[test]
fn a_track_of_a_package_becomes_a_road() {
    let oval = "points = \"\"\"\n0 0\n0 -150\n60 -220\n160 -220\n220 -150\n220 0\n160 70\n60 70\n\"\"\"\n\
                [materials]\nroad = \"lamps_road\"\n";
    let more = [("packages/lamps/tracks/oval.toml", oval), ("packages/lamps/surfaces.toml", "[asphalt]\ngrip = 0.5\n")];
    let (mut a, _) = play("package_track", &more);
    a.load_infos(&["track_oval".to_string()].into()).unwrap();
    assert!(a.models["track_oval"].materials.iter().any(|m| m == "lamps_road"));
}
#[test]
fn a_module_that_moved_into_a_package_is_there_once() {
    let more = [
        ("game.toml", "title = \"t\"\nstart = \"lamps\"\n[packages]\nlamps = \"1\"\nempty = \"1\"\nrpg = \"0.1\"\n"),
        ("packages/rpg/package.toml", "name = \"rpg\"\nversion = \"0.1.0\"\n"),
        (
            "packages/rpg/scripts/bag.luau",
            "require(\"skald/logic\").add(\"has\", function() return 7 end) return { 7 }",
        ),
        ("packages/rpg/scripts/words.luau", "return { words = { has = \"@rpg/bag\" } }"),
    ];
    let (_, mut g) = play("package_moved", &more);
    assert_eq!(g.eval("return require('skald/bag')[1]").unwrap(), "7");
    assert_eq!(g.eval("return require('@skald/bag') == require('@rpg/bag')").unwrap(), "true");
    assert_eq!(g.eval("return require('skald/logic').value('has(1)')").unwrap(), "7");
    assert_eq!(g.eval("return type(require('skald/quests').begin)").unwrap(), "function");
    let (_, mut g) = play("package_stayed", &[]);
    assert_eq!(g.eval("return type(require('skald/bag').give)").unwrap(), "function");
}
#[test]
fn every_word_of_the_engine_is_there_after_its_module() {
    let (_, mut g) = play("package_words_engine", &[]);
    let code = "local logic, n, wrong = require('skald/logic'), 0, {}\n\
                for _, from in _words() do for word in require(from).words do\n\
                n += 1 logic.wake(word) if type(logic.value(word)) ~= 'function' then table.insert(wrong, word) end\n\
                end end return n > 30, table.concat(wrong, ' ')";
    assert_eq!(g.eval(code).unwrap().trim(), "true");
}
#[test]
fn a_part_of_a_package_stands_beside_those_of_the_engine() {
    let more = [("packages/lamps/parts/lamps_glow.luau", "return { keys = {} }")];
    let (_, mut g) = play("package_parts", &more);
    let code = "local all = require('skald/parts').kinds() return table.find(all, 'lamps_glow') ~= nil, \
                table.find(all, 'door') ~= nil, table.find(all, 'mind') ~= nil, #all";
    assert_eq!(g.eval(code).unwrap(), "true true true 16");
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

fn post() -> RawMesh {
    let mut m = RawMesh { materials: vec!["lamps_iron".into()], ..Default::default() };
    for k in 0..6 {
        let mut n = Vec3::ZERO;
        n[k / 2] = if k % 2 == 0 { 1.0 } else { -1.0 };
        let (u, first) = (n.yzx(), m.vertices.len() as u32);
        let v = n.cross(u);
        for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let pos = (n + u * a + v * b).into();
            m.vertices.push(Vertex { pos, normal: pack_normal(n), ..Default::default() });
        }
        m.indices.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
        m.tri_material.extend([0, 0]);
    }
    m
}
const DEMO: [(&str, &str); 4] = [
    ("packages/lamps/scenes/demo.toml", "[[entity]]\nname = \"post\"\nmodel = \"lamps_post\"\n"),
    ("packages/lamps/scripts/demo.luau", "function start() store.demo = true end"),
    ("packages/lamps/materials.toml", "[lamps_iron]\n"),
    ("packages/lamps/models/.keep", ""),
];

#[test]
fn an_example_brings_its_own_models() {
    let (a, mut g) = play("package_example", &DEMO);
    post().save(&a.game.join("packages/lamps/models/lamps_post.skraw")).unwrap();
    let post = "lamps_post".to_string();
    assert!(!a.all_models().unwrap().contains(&post) && !a.needs(Some("lamps")).unwrap().models.contains(&post));
    assert!(a.models_for("lamps/demo").unwrap().contains(&post));
    assert!(a.needs(Some("lamps/demo")).unwrap().models.contains(&post));
    let there = |g: &Game| g.world.borrow().entities.iter().any(|e| e.name == "post" && e.model == post);
    let mut own = Game::new(&a, "lamps/demo", Default::default()).unwrap();
    run(&mut own, &a, 2);
    assert!(there(&own));
    assert_eq!(own.eval("return store.demo").unwrap(), "true");
    g.eval("world:load('lamps/demo')").unwrap();
    run(&mut g, &a, 3);
    assert_eq!(g.world.borrow().scene_name, "lamps/demo");
    assert!(there(&g));
}
#[test]
fn an_example_without_its_model_says_which_one() {
    let (a, _) = play("package_example_gone", &DEMO);
    let e = format!("{:#}", Game::new(&a, "lamps/demo", Default::default()).err().unwrap());
    assert!(e.contains("model 'lamps_post'"), "{e}");
}
