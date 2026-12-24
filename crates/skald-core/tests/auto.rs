//! Rennen ohne Bild: Boxenstopp und Wiederholung.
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
[[patch]]
from = 5
to = 158
side = "left"
width = 13
surface = "concrete"
[pit]
from = 45
to = 120
side = "left"
blend = 35
stands = 4
speed = 14
"#;
const SCENE: &str = "track = \"ring\"\npreload = [\"gt\"]\n[[entity]]\npos = [0, -0.5, 0]\n\
                 collider = { shape = \"box\", size = [400, 0.5, 400] }";

/// Ein Fahrer mit einem Platten holt sich an der Box einen neuen Reifen und fährt weiter
#[test]
fn a_puncture_ends_at_the_pit() {
    let script = r#"
        race = require("skald/race")
        local cars, hit = {}, false
        stops = {}
        for i = 1, 3 do cars[i] = world:spawn({ name = "c" .. i, car = "gt" }) end
        race.start({ cars = cars, watch = true, laps = 9, level = 0.7, pits = true, grid = 0.2, countdown = 0.3 })
        on("pit_stop", function(e) stops[e.who.name] = (stops[e.who.name] or 0) + 1 end)
        function tick()
            if hit or race.state ~= "racing" or race.clock < 4 then return end
            hit = true
            cars[2].car:puncture(1, 1)
        end
        function flat() return cars[2].car.wheels[1].flat end
        function way() return cars[2].car.total end
    "#;
    let a = game("box", &[("scenes/s.toml", SCENE), ("scripts/s.luau", script), ("tracks/ring.toml", RING)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 60 * 8);
    let flat: f32 = g.eval("return flat()").unwrap().parse().unwrap();
    assert!(flat > 0.9, "{flat}");
    for _ in 0..120 {
        run(&mut g, &a, 60);
        if g.eval("return stops.c2 or 0").unwrap() == "1" {
            break;
        }
    }
    assert_eq!(g.eval("return stops.c2 or 0, stops.c1 or 0, flat()").unwrap(), "1 0 0");
    let before: f32 = g.eval("return way()").unwrap().parse().unwrap();
    run(&mut g, &a, 60 * 15);
    let after: f32 = g.eval("return way()").unwrap().parse().unwrap();
    assert!(after > before + 150.0, "{before} {after}");
}

/// Das Band zeigt die Autos dort, wo sie waren, und danach stehen sie wieder, wo das Rennen aufgehört hat
#[test]
fn a_replay_shows_what_was_and_puts_everything_back() {
    let script = r#"
        race = require("skald/race")
        local cars = {}
        for i = 1, 3 do cars[i] = world:spawn({ name = "c" .. i, car = "gt" }) end
        race.start({ cars = cars, watch = true, laps = 9, replay = true, grid = 0.2, countdown = 0.3 })
        function note() seen = { t = time.now, pos = cars[2].pos, kmh = cars[2].car.kmh } end
        function show()
            here = cars[2].pos
            race.replay.play({ from = seen.t, who = "c2" })
            race.replay.paused, began = true, time.now
        end
        -- Mitten in dem, was während der Wiederholung verging
        function hole()
            local at = world:replay_cars((began + ended) / 2)
            world:replay_cars(nil)
            return at - ended
        end
        function away() return vector.magnitude(cars[2].pos - seen.pos) end
        function faster() return math.abs(cars[2].car.kmh - seen.kmh) end
        function back() return vector.magnitude(cars[2].pos - here) end
        function total() return cars[2].car.total end
    "#;
    let a = game("band", &[("scenes/s.toml", SCENE), ("scripts/s.luau", script), ("tracks/ring.toml", RING)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let get = |g: &mut Game, s: &str| -> f32 { g.eval(s).unwrap().parse().unwrap() };
    run(&mut g, &a, 60 * 8);
    g.eval("note()").unwrap();
    run(&mut g, &a, 60 * 5);
    assert!(get(&mut g, "return away()") > 40.0);
    let total = get(&mut g, "return total()");
    g.eval("show()").unwrap();
    run(&mut g, &a, 3);
    // Ein Bild Unterschied darf sein: Das Skript sieht, was der Schritt davor hinterließ
    let speed = get(&mut g, "return seen.kmh") / 3.6;
    assert!(get(&mut g, "return away()") < 0.1 + speed / 30.0);
    assert!(get(&mut g, "return faster()") < 3.0);
    g.eval("race.replay.paused = false").unwrap();
    run(&mut g, &a, 60);
    assert!(get(&mut g, "return away()") > 5.0, "it moves");
    assert_eq!(get(&mut g, "return total()"), total, "a replay counts no metres");
    g.eval("race.replay.stop() ended = time.now").unwrap();
    assert!(get(&mut g, "return back()") < 0.01);
    run(&mut g, &a, 60);
    assert!(get(&mut g, "return total()") > total + 5.0, "the race goes on");
    let hole = get(&mut g, "return hole()");
    assert!((-0.01..0.05).contains(&hole), "a second replay skips what nobody recorded: {hole}");
}

/// Der Bug, den der Wagen davor verlor, liegt unter dem Boden: Die Räder hängen in der Luft, und doch fährt es weiter
#[test]
fn a_car_on_top_of_a_lost_part_gets_away() {
    let script = r#"
        local gt = world:spawn({ name = "gt", car = "gt", pos = v3(0, 0.3, 0) })
        function tick() gt.car.throttle = 0.6 end
        function far() return vector.magnitude(gt.pos) end
    "#;
    let part = "\n[[entity]]\nname = \"nose\"\npos = [0, 0.03, 0]\nmass = 11\n\
                collider = { shape = \"box\", size = [0.85, 0.22, 0.28], offset = [0, 0.22, 0] }";
    let scene = format!("{SCENE}{part}");
    let a = game("bug", &[("scenes/s.toml", &scene), ("scripts/s.luau", script), ("tracks/ring.toml", RING)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 60 * 6);
    let far: f32 = g.eval("return far()").unwrap().parse().unwrap();
    assert!(far > 15.0, "{far}");
}

/// Wer mitten in einem anderen Auto auf die Straße zurückkommt, schleudert es nicht weg und stößt erst wieder an, wenn er
/// daneben steht
#[test]
fn a_car_put_back_into_another_one_drives_out_of_it() {
    let script = r#"
        local a = world:spawn({ name = "a", car = "gt", pos = v3(0, 0.05, -40) })
        local b = world:spawn({ name = "b", car = "gt", pos = v3(0.4, 0.05, -41) })
        a.car.held, b.car.ghost = true, true
        function solid() b.car.ghost = false end
        function go() b.car.throttle = 0.6 end
        function pushed() return math.abs(a.pos.x) + math.abs(a.pos.z + 40) end
        function ghost() return if b.car.ghost then 1 else 0 end
    "#;
    let a = game("geist", &[("scenes/s.toml", SCENE), ("scripts/s.luau", script), ("tracks/ring.toml", RING)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let get = |g: &mut Game, s: &str| -> f32 { g.eval(s).unwrap().parse().unwrap() };
    run(&mut g, &a, 30);
    g.eval("solid()").unwrap();
    run(&mut g, &a, 60);
    assert_eq!(get(&mut g, "return ghost()"), 1.0, "it still stands in the other one");
    g.eval("go()").unwrap();
    run(&mut g, &a, 60 * 4);
    assert_eq!(get(&mut g, "return ghost()"), 0.0);
    let pushed = get(&mut g, "return pushed()");
    assert!(pushed < 0.3, "{pushed}");
}

/// Nach dem Laden hat das Auto noch seinen Platten, seine Schrammen und seine Runden, und es steht, wo es stand
#[test]
fn a_car_is_in_the_save_with_all_that_happened_to_it() {
    let car = "\n[[entity]]\nname = \"gt\"\ncar = \"gt\"\npos = [0, 0.05, 0]";
    let scene = format!("{SCENE}{car}");
    let a = game("stand", &[("scenes/s.toml", &scene), ("scripts/s.luau", ""), ("tracks/ring.toml", RING)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 5);
    g.eval("c = world:find('gt').car; c:puncture(1, 0.1); c.scratches = { 0.5, 0, 0, 0 }; c.throttle = 0.5").unwrap();
    run(&mut g, &a, 120);
    let state = "local e = world:find('gt'); local c = e.car; return c.wheels[1].flat, c.wheels[2].flat, \
                 c.scratches[1], math.round(e.pos.z)";
    let was = g.eval(state).unwrap();
    assert!(was.starts_with("1 0 0.5 -"), "{was}");
    let store = g.world.borrow_mut().kept(true);
    let mut g = Game::new(&a, "s", store).unwrap();
    run(&mut g, &a, 1);
    assert_eq!(g.eval(state).unwrap(), was);
}

/// Ein umgefallenes Motorrad liegt nach dem Laden noch da, und niemand stürzt dabei noch einmal
#[test]
fn a_fallen_motorcycle_still_lies_there_after_loading() {
    let bike = "\n[[entity]]\nname = \"bike\"\ncar = \"bike\"\npos = [3, 0.6, 0]\nrot = [0, 0, 85]";
    let scene = format!("{SCENE}{bike}");
    let script = "falls = 0 on('thrown', function() falls += 1 end)";
    let a = game("liegt", &[("scenes/s.toml", &scene), ("scripts/s.luau", script), ("tracks/ring.toml", RING)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 120);
    let state = "local c = world:find('bike').car; return c.fallen, math.abs(c.lean) > 45, falls";
    assert_eq!(g.eval(state).unwrap(), "true true 1");
    let store = g.world.borrow_mut().kept(true);
    let mut g = Game::new(&a, "s", store).unwrap();
    run(&mut g, &a, 30);
    assert_eq!(g.eval(state).unwrap(), "true true 0");
}

/// Mitten im Rennen von vorn: Wer die Fahrer angestellt hat, stellt sie neu an, und niemand bringt etwas mit
#[test]
fn a_race_begins_again_while_it_runs() {
    let script = r#"
        race = require("skald/race")
        cars = {}
        for i = 1, 3 do cars[i] = world:spawn({ name = "c" .. i, car = "gt" }) end
        cars[3].car.driver = { level = 0.3 }
        function begin(level)
            race.start({
                cars = { cars[3], cars[1], cars[2] }, players = { cars[1], cars[2] }, rivals = 1, last = false,
                laps = 9, level = level, grid = 0.2, countdown = 0.3,
            })
        end
        function start() begin(0.4) end
        function order()
            local t = {}
            for _, p in race.order() do table.insert(t, p.car.name) end
            return table.concat(t, " ")
        end
        function level(i) return string.format("%.1f", cars[i].car.driver.level) end
    "#;
    let a = game("neu", &[("scenes/s.toml", SCENE), ("scripts/s.luau", script), ("tracks/ring.toml", RING)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 3);
    assert_eq!(g.eval("return race.state, order()").unwrap(), "grid c3 c1 c2 rival 1");
    run(&mut g, &a, 60 * 8);
    assert_eq!(g.eval("return race.state, cars[3].car.total > 10").unwrap(), "racing true");
    // Der Spieler hat noch den Fahrer, der ihn nach dem Ziel ausrollen ließ
    g.eval("cars[1].car.driver = { level = 0.2 } begin(0.9)").unwrap();
    let ask = "return race.state, order(), cars[1].car.driver == nil, level(3), race.clock, cars[3].car.held";
    assert_eq!(g.eval(ask).unwrap(), "grid c3 c1 c2 rival 1 true 0.3 0 true");
    run(&mut g, &a, 60 * 8);
    assert_eq!(g.eval("return race.state, #race.players, cars[3].car.total > 10").unwrap(), "racing 2 true");
    // Verschwindet ein Auto, wartet niemand darauf
    g.eval("cars[2]:remove()").unwrap();
    run(&mut g, &a, 3);
    assert_eq!(g.eval("return race.state, #race.players").unwrap(), "racing 1");
}
