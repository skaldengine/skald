//! `skald/match/ranks`: Wertung über Partien hinweg, mit einem Spiel aus reinen Zahlen
mod hilfe;

use hilfe::{game, run};
use skald_core::script::Game;

#[test]
fn stronger_opponents_bring_more() {
    let s = r#"
        local gains = require("skald/match/ranks").gains
        local function side(rating, won, score) return { rating = rating, won = won, wins = 0, score = score or 0 } end
        local even = gains({ side(1000, true), side(1000, false) })
        assert(even[1] == 0.5 and even[2] == -0.5)
        local up = gains({ side(800, true), side(1200, false) })
        assert(up[1] > 0.9 and math.abs(up[1] + up[2]) < 1e-9)
        -- Unentschieden hilft dem Schwächeren
        local tie = gains({ side(800, false, 5), side(1200, false, 5) })
        assert(tie[1] > 0.4 and tie[2] < -0.4)
        -- Jeder gegen jeden: Auch der zweite Platz zählt
        local all = gains({ side(1000, true, 9), side(1000, false, 5), side(1000, false, 1) })
        assert(all[1] == 0.5 and all[2] == 0 and all[3] == -0.5)
    "#;
    let a = game("rang_rechnen", &[("scenes/s.toml", ""), ("scripts/s.luau", s)]);
    Game::new(&a, "s", Default::default()).unwrap();
}

#[test]
fn leaving_a_duel_does_not_save_the_rating() {
    let s = r#"
        local match, ranks = require("skald/match"), require("skald/match/ranks")
        local function man(name) return { key = name, name = name, team = "", kills = 1, deaths = 1, assists = 0 } end
        ada, bo = man("Ada"), man("Bo")
        g = { players = { ada, bo }, s = {
            ran = 0, phase = "live", wins = { Ada = 0, Bo = 0 }, score = { Ada = 1, Bo = 5 },
        } }
        function g:sides()
            local out = {}
            for _, p in self.players do
                table.insert(out, p.key)
            end
            return out
        end
        function g:side(p) return p.key end
        match.now = g
        ranks.start(g)
        function leave()
            g.s.ran = 100
            table.remove(g.players, 2)
            g.s.wins.Bo, g.s.score.Bo = nil, nil
            emit("match:leave", { p = bo })
        end
        function finish() emit("match:win", { team = "Ada", over = true }) end
    "#;
    let a = game("rang_duell", &[("scenes/s.toml", ""), ("scripts/s.luau", s)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    for code in ["leave()", "finish()"] {
        g.eval(code).unwrap();
        run(&mut g, &a, 3);
    }
    let code = "local r = require('skald/match/ranks'); return r.of('Ada').rating > 1000 and r.of('Bo').rating < 1000";
    assert_eq!(g.eval(code).unwrap(), "true");
}

#[test]
fn matches_count_and_leaving_loses() {
    let s = r#"
        local match, ranks = require("skald/match"), require("skald/match/ranks")
        local function man(name, team, bot)
            return { key = name, name = name, team = team, bot = bot, kills = 3, deaths = 1, assists = 0 }
        end
        ada, bo, cleo = man("Ada", "red"), man("Bo", "blue"), man("Cleo", "blue")
        g = { players = { ada, bo, cleo, man("Bot", "red", { level = "hard" }) }, s = {
            ran = 0, phase = "live", wins = { red = 1, blue = 0 }, score = { red = 9, blue = 4 },
        } }
        function g:sides() return { "red", "blue" } end
        function g:side(p) return p.team end
        match.now = g
        ranks.start(g)
        assert(ada.rating == 1000 and g.players[4].rating == nil)
        function play_on()
            g.s.ran = 100
            table.remove(g.players, 3)
            emit("match:leave", { p = cleo })
        end
        function finish() emit("match:win", { team = "red", over = true }) end
    "#;
    let a = game("rang_partie", &[("scenes/s.toml", ""), ("scripts/s.luau", s)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    for code in ["play_on()", "finish()"] {
        g.eval(code).unwrap();
        run(&mut g, &a, 3);
    }
    let of = |g: &mut Game, what: &str| g.eval(&format!("return require('skald/match/ranks').{what}")).unwrap();
    assert_eq!((of(&mut g, "of('Ada').wins"), of(&mut g, "of('Ada').kills")), ("1".into(), "3".into()));
    assert_eq!(of(&mut g, "of('Ada').rating > 1000 and ada.gain > 0"), "true");
    assert_eq!(of(&mut g, "of('Bo').rating < 1000 and require('skald/match/ranks').of('Bo').games == 1"), "true");
    assert_eq!(of(&mut g, "of('Cleo').rating < 1000"), "true");
    assert_eq!((of(&mut g, "top()[1].name"), of(&mut g, "of('Bot') == nil")), ("Ada".into(), "true".into()));
    let kept = g.world.borrow().store["ranks"]["all"]["people"].as_object().map(|p| p.len());
    assert_eq!(kept, Some(3));
}
