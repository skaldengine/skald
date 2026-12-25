mod support;

use skald_core::{
    assets::Assets,
    script::{Game, Search, listen, searched},
};
use support::{game, run};

fn world(name: &str, script: &str) -> (Assets, Game) {
    let thing = |k: u32| format!("[[entity]]\nname = \"foe{k}\"\ntags = [\"foe\"]\nlight = {{}}\n");
    let scene: String = (0..5).map(thing).collect();
    let a = game(&format!("searches_{name}"), &[("scenes/s.toml", &scene), ("scripts/s.luau", script)]);
    let g = Game::new(&a, "s", Default::default()).unwrap();
    (a, g)
}
fn heard() -> Vec<Search> {
    let mut all = vec![];
    searched(&mut all);
    all
}

#[test]
fn a_search_is_noted_with_the_line_that_asked() {
    let script = "function tick()\n    for _ = 1, 3 do world:all(\"foe\") end\n    world:near(v3(), 9, \"foe\")\nend";
    let (a, mut g) = world("line", script);
    listen(true);
    run(&mut g, &a, 1);
    let all = heard();
    let short: Vec<_> = all.iter().map(|s| (s.at, s.call, s.calls)).collect();
    assert_eq!(short, [("scripts/s.luau:2", "all", 3), ("scripts/s.luau:3", "near", 1)]);
    assert_eq!(all[0].things, 3 * g.world.borrow().entities.len() as u32);
    assert!(heard().is_empty(), "every step begins anew");
}
#[test]
fn a_module_of_the_engine_is_not_blamed_for_the_game() {
    let script = "local who = require(\"skald/who\")\nfunction tick() who.within(\"foe\", v3(), 9) end";
    let (a, mut g) = world("module", script);
    listen(true);
    run(&mut g, &a, 1);
    assert_eq!(heard()[0].at, "scripts/s.luau:2");
}
#[test]
fn many_calls_are_counted_by_samples_and_nothing_is_kept_when_nobody_listens() {
    let (a, mut g) = world("many", "function tick() for _ = 1, 160 do world:all(\"foe\") end end");
    listen(false);
    run(&mut g, &a, 1);
    assert!(heard().is_empty());
    listen(true);
    run(&mut g, &a, 1);
    assert_eq!(heard()[0].calls, 160);
    listen(false);
    assert!(heard().is_empty());
}
#[test]
fn the_lines_of_one_step_are_told_apart_from_those_before() {
    let slow = "function tick()\n    local t = 0\n    for i = 1, 3000000 do t += math.sin(i) end\nend";
    let (a, mut g) = world("lines", slow);
    g.script.watch.listen(true);
    let mut hot = vec![];
    for _ in 0..200 {
        run(&mut g, &a, 1);
        g.script.watch.fresh(&mut hot);
        if !hot.is_empty() {
            break;
        }
    }
    assert!(hot[0].at.starts_with("scripts/s.luau:"), "{hot:?}");
    assert!((hot.iter().map(|h| h.share).sum::<f32>() - 1.0).abs() < 0.01, "{hot:?}");
    hot.clear();
    g.script.watch.fresh(&mut hot);
    assert!(hot.is_empty());
}
