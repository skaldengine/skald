#[allow(dead_code)]
mod support;

use skald_core::{assets::Assets, script::Game};
use support::{frame, game};

fn play(name: &str, script: &str) -> (Game, Assets) {
    let a = game(name, &[("scenes/s.toml", ""), ("scripts/s.luau", script)]);
    (Game::new(&a, "s", Default::default()).unwrap(), a)
}
fn told(g: &mut Game, a: &Assets, n: usize) -> Vec<String> {
    let one = |g: &mut Game| g.tick(a, frame(), [1920, 1080]).err().map(|e| format!("{e:#}"));
    (0..n).filter_map(|_| one(g)).collect()
}

#[test]
fn a_mistake_ends_only_what_made_it() {
    let (mut g, a) = play(
        "mistake_go",
        "count, seen = 0, 0
        function start()
            go(function() wait(0.05) error('the door is stuck') end)
            go(function() wait_for(function() return nothing.here end) end)
            go(function() while true do wait(0) count += 1 end end)
        end
        on_tick(function() if bad then error('the first one fails') end end)
        on_tick(function() seen += 1 end)",
    );
    let all = told(&mut g, &a, 10);
    assert_eq!(all.len(), 2, "each is told once: {all:?}");
    assert!(all[0].contains("attempt to index nil"), "{}", all[0]);
    assert!(all[1].contains("the door is stuck") && all[1].contains("scripts/s.luau:3"), "{}", all[1]);
    assert_eq!(g.eval("return count, seen").unwrap(), "10 10");
    g.eval("bad = true").unwrap();
    let all = told(&mut g, &a, 5);
    assert!(all.len() == 5 && all.iter().all(|e| e.contains("the first one fails")), "{all:?}");
    assert_eq!(g.eval("return count, seen").unwrap(), "15 15");
    assert!((g.world.borrow().time - 15.0 / 60.0).abs() < 1e-4, "the world stood still");
}

#[test]
fn everybody_hears_of_an_event_even_if_one_fails() {
    let (mut g, a) = play(
        "mistake_on",
        "heard, drawn = 0, 0
        on('knock', function() error('nobody at home') end)
        on('knock', function() heard += 1 end)
        on_draw(function() error('no paint') end)
        on_draw(function() drawn += 1 end)
        function tick() emit('knock', {}) end",
    );
    let all = told(&mut g, &a, 3);
    assert!(all.iter().all(|e| e.contains("nobody at home") && e.contains("no paint")), "{all:?}");
    assert_eq!(all.len(), 3);
    assert_eq!(g.eval("return heard, drawn").unwrap(), "3 3");
}

#[test]
fn an_endless_loop_takes_nobody_along() {
    let (mut g, a) = play(
        "mistake_loop",
        "count = 0
        function start()
            go(function() wait(0) while true do end end)
            go(function() while true do wait(0) count += 1 end end)
        end",
    );
    let all = told(&mut g, &a, 4);
    assert!(all.len() == 1 && all[0].contains("more than 3 s"), "{all:?}");
    assert_eq!(g.eval("return count").unwrap(), "3");
}

#[test]
fn a_table_for_a_trail_can_be_used_again_after_a_mistake() {
    let a =
        game("mistake_trail", &[("scenes/s.toml", "[canvas]\n[[entity]]\nname = \"hero\"\n"), ("scripts/s.luau", "")]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let said = g.eval(
        "local t = { who = world:find('hero'), life = 'long' }
        local ok = pcall(function() fx:trail(t) end)
        local kept = t.who == world:find('hero')
        t.life = 0.2
        return ok, kept, fx:trail(t) ~= nil",
    );
    assert_eq!(said.unwrap(), "false true true");
}

#[test]
fn a_script_cannot_give_a_layer_what_the_scene_file_refuses() {
    let layers = "[canvas]\n[[layer]]\nname = \"sky\"\n[[layer]]\nname = \"lake\"\n";
    let a = game("mistake_layer", &[("scenes/s.toml", layers), ("scripts/s.luau", "")]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    g.eval("canvas:layer('lake', { mirror = 'sky', haze = 0.5 })").unwrap();
    for (what, why) in [
        ("canvas:layer('lake', { name = 'sky' })", "keeps its name"),
        ("canvas:layer('lake', { mirror = 'sea' })", "no such layer"),
        ("canvas:layer('sky', { mirror = 'lake' })", "a mirror itself"),
    ] {
        let said = format!("{:#}", g.eval(what).unwrap_err());
        assert!(said.contains(why), "{what}: {said}");
    }
    let w = g.world.borrow();
    let all = &w.flat.as_ref().unwrap().desc.layers;
    let of = |n: &str| all.iter().find(|l| l.name == n).unwrap().mirror.clone();
    assert_eq!((all.len(), of("sky"), of("lake")), (3, String::new(), "sky".into()));
}
