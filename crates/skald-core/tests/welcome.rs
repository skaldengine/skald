#[allow(dead_code)]
mod support;

use skald_core::{assets::Assets, script::Game};
use support::{frame, game, run};

const SCRIPT: &str = "menu = require('skald/menu')
    function greet(o) o = o or {} o.closed = function() over = (over or 0) + 1 end menu.welcome(o) end";

fn play(name: &str, player: bool) -> (Game, Assets) {
    let files = [("scenes/s.toml", ""), ("scripts/s.luau", SCRIPT), ("settings.toml", "languages = ['en', 'de']")];
    let mut a = game(name, &files);
    a.desk.player = player;
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 3);
    (g, a)
}
fn is(g: &mut Game, code: &str) -> String {
    g.eval(&format!("return {code}")).unwrap()
}
fn close(g: &mut Game, a: &Assets) {
    let mut i = frame();
    i.down |= a.desk.settings.actions.bit("menu_back").unwrap();
    g.tick(a, i, [1920, 1080]).unwrap();
    run(g, a, 3);
}

#[test]
fn a_player_is_welcomed_once() {
    let (mut g, a) = play("welcome_player", true);
    assert_eq!(is(&mut g, "settings.fresh"), "true");
    g.eval("greet()").unwrap();
    run(&mut g, &a, 20);
    assert_eq!(is(&mut g, "menu.is_open(), over"), "true nil");
    close(&mut g, &a);
    assert_eq!(is(&mut g, "menu.is_open(), over, settings.fresh"), "false 1 false");
    assert!(g.world.borrow().desk.settings.saved.welcomed);
    g.eval("greet()").unwrap();
    run(&mut g, &a, 3);
    assert_eq!(is(&mut g, "menu.is_open(), over"), "false 2");
}

#[test]
fn nobody_is_welcomed_while_the_game_is_made() {
    let (mut g, a) = play("welcome_maker", false);
    g.eval("greet()").unwrap();
    assert_eq!(is(&mut g, "menu.is_open(), over"), "false 1");
    g.eval("greet({ always = true, title = 'Hello', only = { 'picture.brightness' } })").unwrap();
    run(&mut g, &a, 20);
    assert_eq!(is(&mut g, "menu.is_open(), over"), "true 1");
    close(&mut g, &a);
    assert_eq!(is(&mut g, "menu.is_open(), over"), "false 2");
}

#[test]
fn the_window_shows_the_options_it_was_given() {
    let (mut g, _) = play("welcome_pick", false);
    let first = "{ 'game.language', 'picture.brightness', 'access.subtitles' }";
    let code = format!("#require('skald/menu/page').pick({first})");
    assert_eq!(is(&mut g, &code), "3");
    let e = g.eval("require('skald/menu/page').pick({ 'picture.brigtness' })").unwrap_err().to_string();
    assert!(e.contains("picture.brigtness"), "{e}");
}
