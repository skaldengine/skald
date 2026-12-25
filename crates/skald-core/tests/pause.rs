#[allow(dead_code)]
mod support;

use skald_core::{assets::Assets, script::Game};
use support::{frame, game, run};

const TALK: &str = "== start\nWren: The lamp went out.\n+ I will look.\n    -> end\n";
const CAST: &str = "[Wren]\nname = \"Wren\"\nentity = \"wren\"\n[Hero]\nplayer = true\nentity = \"hero\"\n";
const SCENE: &str = "[canvas]\n[[entity]]\nname = \"hero\"\n[[entity]]\nname = \"wren\"\npos = [0, 1]\n";

fn files(name: &str, script: &str) -> Assets {
    let script = format!("menu, D = require('skald/menu'), require('skald/dialogue')\n{script}");
    game(
        name,
        &[
            ("scenes/s.toml", SCENE),
            ("scripts/s.luau", &script),
            ("dialogue/cast.toml", CAST),
            ("dialogue/wren.talk", TALK),
        ],
    )
}
fn play(name: &str, script: &str) -> (Game, Assets) {
    let a = files(name, script);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 5);
    (g, a)
}
fn tap(g: &mut Game, a: &Assets, action: &str) {
    let mut i = frame();
    i.down |= a.desk.settings.actions.bit(action).unwrap();
    g.tick(a, i, [1920, 1080]).unwrap();
    run(g, a, 3);
}
fn is(g: &mut Game, code: &str) -> String {
    g.eval(&format!("return {code}")).unwrap()
}

#[test]
fn the_pause_key_stops_a_conversation_and_lets_it_go_on() {
    let (mut g, a) = play("pause_talk", "menu.on_pause(true) function start() D.start('wren') end");
    assert_eq!(is(&mut g, "D.active, menu.is_open()"), "true false");
    tap(&mut g, &a, "pause");
    assert_eq!(is(&mut g, "D.active, menu.is_open(), time.scale"), "true true 0");
    ["skip", "jump", "use"].iter().for_each(|k| tap(&mut g, &a, k));
    run(&mut g, &a, 900);
    assert_eq!(is(&mut g, "D.active, #D.choices(), menu.is_open()"), "true 0 true");
    tap(&mut g, &a, "pause");
    assert_eq!(is(&mut g, "D.active, menu.is_open(), time.scale"), "true false 1");
    run(&mut g, &a, 900);
    g.eval("D.next()").unwrap();
    run(&mut g, &a, 5);
    assert_eq!(is(&mut g, "D.choices()[1]"), "I will look.");
}

#[test]
fn a_function_decides_what_the_pause_key_shows() {
    let s = "menu.on_pause(function() asked = (asked or 0) + 1 return what end)
        real = 0
        on_tick(function(_, r) real += r end)";
    let (mut g, a) = play("pause_function", s);
    tap(&mut g, &a, "pause");
    assert_eq!(is(&mut g, "asked, menu.is_open()"), "1 false");
    g.eval("what = { items = { { 'On', function() chosen = true end } } }").unwrap();
    tap(&mut g, &a, "pause");
    assert_eq!(is(&mut g, "asked, menu.is_open()"), "2 true");
    g.eval("real = 0").unwrap();
    run(&mut g, &a, 30);
    assert_eq!(is(&mut g, "real"), "0");
    tap(&mut g, &a, "menu_ok");
    assert_eq!(is(&mut g, "asked, chosen, menu.is_open(), real > 0"), "2 true false true");
    g.eval("menu.on_pause(nil)").unwrap();
    tap(&mut g, &a, "pause");
    assert_eq!(is(&mut g, "asked, (pcall(menu.on_pause, 3))"), "2 false");
}

#[test]
fn an_entry_may_open_the_next_menu() {
    let (mut g, a) = play("pause_next", "");
    let second = "function() menu.pause({ items = { { 'B', function() b = true end } } }) end";
    g.eval(&format!("menu.pause({{ items = {{ {{ 'A', {second} }} }} }})")).unwrap();
    run(&mut g, &a, 3);
    tap(&mut g, &a, "menu_ok");
    assert_eq!(is(&mut g, "b, menu.is_open(), time.scale"), "nil true 0");
    tap(&mut g, &a, "menu_ok");
    assert_eq!(is(&mut g, "b, menu.is_open(), time.scale"), "true false 1");
}
