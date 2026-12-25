#[allow(dead_code)]
mod support;

use skald_core::script::Game;
use support::game;

const GAME: &str = "title = \"t\"\nstart = \"s\"\n[packages]\nlamps = \"1\"\n";
const HEAD: &str = "name = \"lamps\"\nversion = \"1.0.0\"\n";
const INIT: &str = r#"
    local L = {}
    function L.ask(name) return require(name) end
    function L.open() return _net() end
    function L.try(name) return pcall(require, name) end
    function L.later(name)
        local got
        go(function() got = { pcall(require, name) } end)
        return got[1], got[2]
    end
    function L.call(f, ...) return f(...) end
    function L.text() return loadstring("return _net()")() end
    return L
"#;

fn play(name: &str, head: &str, more: &[(&str, &str)]) -> Game {
    let package = format!("{head}{HEAD}");
    let base = [
        ("game.toml", GAME),
        ("net.toml", ""),
        ("scenes/s.toml", ""),
        ("scripts/s.luau", "lamps = require(\"@lamps\")"),
        ("packages/lamps/package.toml", package.as_str()),
        ("packages/lamps/scripts/init.luau", INIT),
        ("packages/lamps/scripts/deep/er.luau", "return function(name) return require(name) end"),
        ("packages/lamps/parts/lamps_glow.luau", "return { ask = function(name) return require(name) end }"),
    ];
    let files: Vec<_> = base.iter().chain(more).copied().collect();
    let a = game(name, &files);
    Game::new(&a, "s", Default::default()).unwrap()
}
fn refused(g: &mut Game, code: &str) {
    let e = g.eval(code).expect_err(code).to_string();
    let says = "the package 'lamps' uses the network without saying so. Write uses = [\"network\"] above [needs] in";
    assert!(e.contains(says) && e.contains("package.toml"), "{code}: {e}");
}

#[test]
fn a_package_that_does_not_say_so_gets_no_network() {
    let mut g = play("network_silent", "format = 2\n", &[]);
    for code in [
        "return lamps.ask('skald/net')",
        "return lamps.ask('@skald/' .. 'net')",
        "return lamps.ask('skald/match')",
        "return lamps.ask('skald/race/online')",
        "return lamps.open()",
        "return lamps.text()",
        "return require('@lamps/deep/er')('skald/net')",
        "return require('lamps/parts/lamps_glow').ask('skald/net')",
        "local ok, e = lamps.try('skald/net') if not ok then error(e) end",
        "local ok, e = lamps.later('skald/net') if not ok then error(e) end",
    ] {
        refused(&mut g, code);
    }
}
#[test]
fn what_the_game_has_loaded_is_refused_as_well() {
    let mut g = play("network_loaded", "format = 2\n", &[]);
    assert_eq!(g.eval("return require('skald/net') ~= nil").unwrap(), "true");
    refused(&mut g, "return lamps.ask('skald/net')");
}
#[test]
fn a_game_is_not_limited() {
    let own = "return { ask = function(name) return require(name) end }";
    let more = [("scripts/lamps/own.luau", own), ("scripts/mine.luau", own)];
    let mut g = play("network_game", "format = 2\n", &more);
    for code in [
        "return require('mine').ask('skald/net') ~= nil",
        "return require('@lamps/own').ask('skald/net') ~= nil",
        "return lamps.call(require('mine').ask, 'skald/net') ~= nil",
        "return _net() ~= nil",
    ] {
        assert_eq!(g.eval(code).unwrap(), "true", "{code}");
    }
}
#[test]
fn modules_that_only_ask_stay_open() {
    let mut g = play("network_ask", "format = 2\n", &[]);
    assert_eq!(g.eval("return lamps.ask('skald/mount').new ~= nil").unwrap(), "true");
    assert_eq!(g.eval("return lamps.ask('skald/players').start ~= nil").unwrap(), "true");
}
#[test]
fn who_says_so_or_has_the_first_format_runs() {
    for (name, head) in [("network_said", "format = 2\nuses = [\"network\"]\n"), ("network_first", "")] {
        let mut g = play(name, head, &[]);
        assert_eq!(g.eval("return lamps.ask('skald/net') ~= nil").unwrap(), "true", "{name}");
        assert_eq!(g.eval("return lamps.open() ~= nil").unwrap(), "true", "{name}");
    }
}
