//! Was aus Rennen ein Rennspiel macht: Werkstatt, Meisterschaft, Wetterplan, Driftpunkte, Gegner, die sich anpassen.
mod hilfe;

use hilfe::{game, run};
use skald_core::script::Game;

const RING: &str = r#"
width = 12
points = """
0 0
0 -150
60 -220
160 -220
220 -150
220 0
160 70
60 70
"""
[grid]
slots = 6
"#;
const SCENE: &str = "track = \"ring\"\npreload = [\"gt\"]\n[[entity]]\npos = [0, -0.5, 0]\n\
                 collider = { shape = \"box\", size = [400, 0.5, 400] }";
const SHOP: &str = r#"
[[part]]
name = "chip"
slot = "Engine"
price = 100
scale = { "engine.torque" = 1.2 }
[[part]]
name = "light"
slot = "Body"
price = 900
add = { mass = -100 }
[[part]]
name = "springs"
slot = "Chassis"
price = 50
scale = { "axles.spring" = 1.5 }
[[slider]]
name = "bar"
path = "rear.bar"
from = 0.5
to = 1.5
needs = "springs"
"#;

/// Teile kosten Geld, ändern die Physik und lassen sich wieder ausbauen
#[test]
fn a_part_costs_money_and_changes_the_car() {
    let script = r#"
        shop = require("skald/race/workshop")
        shop.start({ money = 500 })
        e = world:spawn({ name = "player", car = "gt" })
        function near(a, b) return math.abs(a - b) < 0.01 * math.abs(b) end
    "#;
    let files =
        [("scenes/s.toml", SCENE), ("scripts/s.luau", script), ("tracks/ring.toml", RING), ("workshop.toml", SHOP)];
    let a = game("werkstatt", &files);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 2);
    assert_eq!(g.eval("return shop.fit('gt', 'light')").unwrap(), "false too expensive");
    assert_eq!(g.eval("return shop.fit('gt', 'chip'), shop.money()").unwrap(), "true 400");
    // Ohne das Teil, das er braucht, wirkt ein Regler nicht
    g.eval("shop.tune('gt', 'bar', 1.5)").unwrap();
    assert_eq!(g.eval("return #shop.build('gt'), shop.dials('gt')[1].missing").unwrap(), "1 needs springs");
    g.eval("shop.fit('gt', 'springs') shop.apply(e.car)").unwrap();
    run(&mut g, &a, 2);
    let ask = "return e.car.built, near(e.car:spec('front.spring'), e.car:spec('front.spring', true) * 1.5), \
               near(e.car:spec('rear.bar'), e.car:spec('rear.bar', true) * 1.5), \
               shop.rate('gt').kw > world:rate_car('gt').kw * 1.1";
    assert_eq!(g.eval(ask).unwrap(), "true true true true");
    // Ausgebaut fährt es wieder wie ab Werk, und das Teil gehört ihm noch
    g.eval("shop.remove('gt', 'Engine') shop.remove('gt', 'Chassis') shop.apply(e.car)").unwrap();
    run(&mut g, &a, 2);
    assert_eq!(g.eval("return e.car.built, shop.fit('gt', 'chip'), shop.money()").unwrap(), "false true 350");
    // Ein Gegner bleibt unter der Grenze
    let ask = "local base = world:rate_car('gt').points local _, p = shop.rival('gt', base + 5, 0.3) \
               return p >= base and p <= base + 5";
    assert_eq!(g.eval(ask).unwrap(), "true");
}

/// Eine Runde nach der anderen: Punkte, Preisgeld, Endstand, und danach ist sie vorbei
#[test]
fn a_championship_ends_and_pays() {
    let cup = "title = \"Cup\"\nprize = [10, 5]\nbonus = [100, 50]\n[[rounds]]\nscene = \"s\"\nlaps = 9\n\
               [[drivers]]\nname = \"Ada\"\nlevel = 0.4";
    let script = r#"
        race = require("skald/race")
        series = require("skald/race/series")
        shop = require("skald/race/workshop")
        shop.start({ money = 0, free = true })
        e = world:spawn({ name = "player", car = "gt" })
        series.enter("cup", true)
        series.race({ player = e, watch = true, grid = 0.2, countdown = 0.3 })
        on("series", function(x) told = x end)
    "#;
    let files = [
        ("scenes/s.toml", SCENE),
        ("scripts/s.luau", script),
        ("tracks/ring.toml", RING),
        ("workshop.toml", SHOP),
        ("championships/cup.toml", cup),
    ];
    let a = game("pokal", &files);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 60 * 3);
    let ask = "return race.state, race.laps, #race.order(), string.format('%.1f', world:find('Ada').car.driver.level)";
    assert_eq!(g.eval(ask).unwrap(), "racing 9 2 0.4");
    assert_eq!(g.eval("return series.list()[1].title, series.now(), series.won('cup')").unwrap(), "Cup cup nil");
    // Als wäre es im Ziel
    g.eval("race.options.on_finish({ { car = e, place = 1 }, { car = world:find('Ada'), place = 2 } })").unwrap();
    run(&mut g, &a, 2);
    let ask =
        "return series.result.place, series.result.money, series.won('cup'), series.now(), shop.money(), told.over";
    assert_eq!(g.eval(ask).unwrap(), "1 110 1 nil 110 true");
}

/// Der Regen kommt, wenn der Erste so weit ist, und ein Tippfehler im Plan sagt, was es gibt
#[test]
fn rain_comes_in_the_lap_it_was_planned_for() {
    let script = r#"
        race = require("skald/race")
        e = world:spawn({ name = "player", car = "gt" })
        race.start({
            cars = { e }, watch = true, laps = 3, grid = 0.2, countdown = 0.3,
            weather = { { at = 0.1, state = "rain", fade = 1 }, { at = 2.5, state = "fair" } },
        })
        on("race_weather", function(x) came = came or e.car.total / world:track().length end)
    "#;
    let scene = format!("{SCENE}\n[weather]\nstate = \"fair\"");
    let a = game("regen", &[("scenes/s.toml", &scene), ("scripts/s.luau", script), ("tracks/ring.toml", RING)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 60 * 2);
    assert_eq!(g.eval("return race.sky.next().state, came").unwrap(), "rain nil");
    run(&mut g, &a, 60 * 18);
    let came: f32 = g.eval("return came").unwrap().parse().unwrap();
    assert!((0.1..0.2).contains(&came), "{came}");
    assert!(g.eval("race.start({ cars = { e }, weather = { { at = 1, sate = 'rain' } } })").is_err());
}

/// Wer gewinnt, bekommt schnellere Gegner, wer hinterherfährt, langsamere, und nie mit einem Sprung
#[test]
fn opponents_follow_the_pace_of_the_player() {
    let script = r#"
        adapt = require("skald/race/adapt")
        adapt.start({ start = 0.5, name = "t" })
        function lap(own, ...)
            local list = { { car = "me", best = own } }
            for i, t in { ... } do table.insert(list, { car = i, best = t }) end
            return string.format("%.2f", (adapt.learn(list, "me")))
        end
    "#;
    let a = game("koennen", &[("scenes/s.toml", ""), ("scripts/s.luau", script)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    assert_eq!(g.eval("return lap(50, 60, 61, 62)").unwrap(), "0.62");
    assert_eq!(g.eval("return lap(90, 60, 61, 62)").unwrap(), "0.50");
    // Ohne gültige Runde war es zu schwer
    assert_eq!(g.eval("return lap(nil, 60, 61, 62) < '0.50'").unwrap(), "true");
    assert_eq!(g.eval("adapt.reset() return adapt.level()").unwrap(), "0.5");
}
