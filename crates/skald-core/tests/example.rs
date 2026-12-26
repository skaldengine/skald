#[allow(dead_code)]
mod support;

use serde_json::{Map, Value, json};
use skald_core::{assets::Assets, input::Replay, script::Game};
use support::{game, run};

const GAME: &str = "title = \"t\"\nstart = \"s\"\n[packages]\nstall = \"1\"\n";
const DEMO: &str = "function start() store.seen = (store.seen or 0) + 1 end\n\
                    on_tick(function() if input:pressed('journal') then store.read = true end end)";
const FILES: [(&str, &str); 16] = [
    ("game.toml", GAME),
    ("scenes/s.toml", ""),
    ("scripts/s.luau", ""),
    ("facts.toml", "[gate]\nopen = false\n"),
    ("items.toml", "[coin]\nname = \"Taler\"\n"),
    ("bots/reader.luau", "return function() return { journal = true } end"),
    ("packages/stall/package.toml", "name = \"stall\"\nversion = \"1.0.0\"\n"),
    ("packages/stall/scenes/demo.toml", ""),
    ("packages/stall/scenes/next.toml", ""),
    ("packages/stall/scripts/demo.luau", DEMO),
    ("packages/stall/scripts/next.luau", ""),
    ("packages/stall/example/facts.toml", "[smith]\npaid = false\n"),
    ("packages/stall/example/items.toml", "[coin]\nname = \"Coin\"\n[apple]\nname = \"Apple\"\n"),
    ("packages/stall/example/bag.toml", "money = \"coin\"\n[items]\ncoin = 6\n"),
    ("packages/stall/example/input.toml", "[[action]]\nname = \"journal\"\nkeys = [\"KeyJ\"]\n"),
    ("packages/stall/example/cutscenes/lamp.toml", "length = 3\n"),
];

fn store(v: Value) -> Map<String, Value> {
    v.as_object().unwrap().clone()
}
fn begin(name: &str, scene: &str) -> (Assets, Game) {
    let a = game(name, &FILES);
    a.saves.open(&a.game.join("../../saves"));
    let mut g = Game::new(&a, scene, store(json!({"gold": 7, "facts": {"gate.open": true}}))).unwrap();
    run(&mut g, &a, 2);
    (a, g)
}
fn go(a: &Assets, g: &mut Game, scene: &str) {
    g.eval(&format!("world:load('{scene}')")).unwrap();
    run(g, a, 3);
    assert_eq!(g.world.borrow().scene_name, scene);
}
fn all_files(a: &Assets) -> Vec<(std::path::PathBuf, Vec<u8>)> {
    let all = skald_core::files::walk(&a.game);
    all.into_iter().map(|p| (p.clone(), std::fs::read(p).unwrap())).collect()
}

#[test]
fn an_example_has_its_files_and_the_game_never_sees_them() {
    let (a, mut g) = begin("example_files", "s");
    let before = all_files(&a);
    let there = "return tostring(facts:has('smith')) .. tostring(pcall(data, 'cutscenes/lamp'))";
    assert!(g.eval(there).unwrap().starts_with("nilfalse"));
    go(&a, &mut g, "stall/demo");
    assert_eq!(g.eval("return facts.smith.paid, data('cutscenes/lamp').length").unwrap(), "false 3");
    assert_eq!(g.eval("return require('skald/bag').count('coin')").unwrap(), "6");
    assert_eq!(g.eval("return require('skald/bag').name('coin')").unwrap(), "Taler");
    assert_eq!(g.eval("return require('skald/bag').name('apple')").unwrap(), "Apple");
    go(&a, &mut g, "s");
    assert!(g.eval(there).unwrap().starts_with("nilfalse"));
    assert!(before == all_files(&a), "the files of the game are as they were");
}
#[test]
fn the_store_and_the_saves_of_the_game_stay_as_they_are() {
    let (a, mut g) = begin("example_store", "s");
    g.eval("require('skald/save').write('mine')").unwrap();
    let game_store = |g: &Game| g.world.borrow().store_of_game()["gold"].clone();
    go(&a, &mut g, "stall/demo");
    assert_eq!(g.eval("return store.gold == nil, store.seen, facts.gate.open").unwrap(), "true 1 false");
    assert_eq!(g.eval("return #require('skald/save').list()").unwrap(), "0");
    g.eval("store.gold = 1 require('skald/save').write('mine')").unwrap();
    run(&mut g, &a, 2);
    assert_eq!((g.eval("return #require('skald/save').list()").unwrap(), game_store(&g)), ("1".into(), json!(7)));
    go(&a, &mut g, "stall/next");
    assert_eq!(g.eval("return store.gold, store.seen").unwrap(), "1 1");
    g.eval("store.gold = 2 require('skald/save').load('mine')").unwrap();
    run(&mut g, &a, 3);
    assert_eq!(
        (g.eval("return store.gold").unwrap(), g.world.borrow().scene_name.clone()),
        ("1".into(), "stall/demo".into())
    );
    assert_eq!((game_store(&g), a.saves.load("mine").unwrap().1["gold"].clone()), (json!(7), json!(7)));
    go(&a, &mut g, "s");
    assert_eq!(g.eval("return store.gold, store.seen == nil, facts.gate.open").unwrap(), "7 true true");
}
#[test]
fn a_new_start_of_an_example_keeps_the_game_apart() {
    let (a, g) = begin("example_again", "s");
    let gold = |g: &Game| g.world.borrow().store_of_game().get("gold").cloned();
    let mut demo = g.again(&a, "stall/demo", Map::new()).unwrap();
    run(&mut demo, &a, 2);
    assert_eq!((gold(&demo), demo.eval("return store.gold == nil").unwrap()), (Some(json!(7)), "true".into()));
    demo.eval("store.gold = 3").unwrap();
    run(&mut demo, &a, 1);
    let mut empty = demo.again(&a, "stall/demo", Map::new()).unwrap();
    assert_eq!((gold(&empty), empty.eval("return store.gold == nil").unwrap()), (Some(json!(7)), "true".into()));
    let kept = demo.world.borrow().store.clone();
    let mut full = demo.again(&a, "stall/demo", kept.clone()).unwrap();
    assert_eq!((gold(&full), full.eval("return store.gold").unwrap()), (Some(json!(7)), "3".into()));
    let mut back = demo.again(&a, "s", kept).unwrap();
    assert_eq!(back.eval("return store.gold").unwrap(), "7");
}
#[test]
fn keys_of_an_example_work_there_for_players_bots_and_recordings() {
    let (a, mut g) = begin("example_keys", "stall/demo");
    assert!(a.desk.settings.actions.bit("journal").is_err());
    g.set_bot(&a, Some("reader")).unwrap();
    run(&mut g, &a, 3);
    assert_eq!(g.eval("return store.read").unwrap(), "true");
    let mut back = g.resimulate(&a, g.replay.frames.len(), std::time::Duration::MAX).unwrap();
    assert_eq!(back.eval("return store.read, store.seen").unwrap(), "true 1");
    let file = a.game.join("../../recording.txt");
    g.replay.save(&file).unwrap();
    let scene = Replay::scene_in(&file).unwrap();
    let read = Replay::load(&file, &a.actions_in(&scene).unwrap()).unwrap();
    let mut again = Game::play(&a, &read, usize::MAX).unwrap();
    assert_eq!(again.eval("return store.read").unwrap(), "true");
    g.set_bot(&a, None).unwrap();
    go(&a, &mut g, "s");
    assert!(g.eval("return input:pressed('journal')").unwrap_err().to_string().contains("journal"));
    assert!(!g.world.borrow().desk.settings.actions.names().contains(&"journal"));
}
