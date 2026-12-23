//! Die Bausteine in `lua/`, soweit sie ohne Figur und ohne Bild auskommen. Alles andere prüfen die Testspieler der
//! Vorlagen und die Laborszene `modi`.
#[allow(dead_code)]
mod hilfe;

use hilfe::{game, run};
use skald_core::script::Game;

/// Führt ein Skript mit `assert` aus, dazu `n` Bilder
fn play(name: &str, scene: &str, script: &str, n: usize) -> Game {
    let a = game(name, &[("scenes/s.toml", scene), ("scripts/s.luau", script)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, n);
    g
}

#[test]
fn grid_finds_ways_and_undoes() {
    let s = r#"
        local grid = require("skald/grid")
        local g = grid.read({ "xxxxx", "xa..x", "xxx.x", "x...x", "xxxxx" }, { x = "wall", a = "hero" }, { size = 2 })
        local a = g:find("hero")[1]
        assert(a.x == 2 and a.z == 2 and g.wide == 5 and #g:find("wall") == 18)
        assert(#g:way(a, { x = 2, z = 4 }) == 6)
        assert(g:way(a, { x = 1, z = 1 }) == nil)
        local x, z = g:cell(g:pos(4, 3))
        assert(x == 4 and z == 3 and g:pos(3, 3) == v3())
        g:mark("before")
        g:set(4, 3, "wall")
        assert(g:way(a, { x = 2, z = 4 }) == nil)
        local ok, more = g:undo()
        assert(ok and more == "before" and g:get(4, 3) == nil and not g:undo())
    "#;
    play("grid", "", s, 1);
}

#[test]
fn score_counts_and_remembers() {
    let s = r#"
        local score = require("skald/score")
        score.add("goals", 2, "red")
        score.add("goals", 1, "blue")
        score.add("goals", 1, "green")
        assert(score.get("goals") == 4 and score.get("goals", "red") == 2)
        local t = score.table("goals")
        assert(t[1].who == "red" and t[2].who == "blue" and t[3].who == "green")
        assert(score.best("lap", 61, "low") and not score.best("lap", 62, "low") and score.record("lap") == 61)
        assert(score.time(61.4) == "1:01.40" and score.time(59.999) == "0:59.99" and score.time(125, 0) == "2:05")
        local c = score.clock("run")
        c:start()
        function tick() if time.now > 1 then c:stop() end end
        function secs() return c.secs end
    "#;
    let mut g = play("score", "", s, 120);
    let secs: f32 = g.eval("return secs()").unwrap().parse().unwrap();
    assert!((secs - 1.0).abs() < 0.05, "{secs}");
}

#[test]
fn phases_follow_each_other() {
    let s = r#"
        seen = ""
        on("phase", function(ev) seen ..= ev.before .. ">" .. ev.name .. " " end)
        local game = require("skald/phase").new({
            ready = { secs = 0.5, next = "play" },
            play = { tick = function(g) if g.t > 0.5 then g:go("over", "won") end end },
            over = { start = function(_, how) seen ..= how end },
        }, "ready")
    "#;
    let mut g = play("phase", "", s, 90);
    assert_eq!(g.eval("return seen").unwrap(), ">ready ready>play play>over won");
    let bad = game(
        "phase_bad",
        &[
            ("scenes/s.toml", ""),
            ("scripts/s.luau", "require('skald/phase').new({ a = { secs = 1, next = 'b' } }, 'a')"),
        ],
    );
    let e = Game::new(&bad, "s", Default::default()).err().map(|e| format!("{e:#}")).unwrap_or_default();
    assert!(e.contains("which is missing"), "{e}");
}

/// Die reine Rechnung der Bewegung: anlaufen, kurzer und langer Sprung, zweiter Sprung, Ausfall
#[test]
fn moving_feels_the_same_at_any_frame_rate() {
    let s = r#"
        local F = require("skald/move/feel")
        local function jump(dt, held, twice)
            local o = F.options({ jumps = 2 }, "test")
            local st, y, vy, top = F.fresh(0), 0, 0, 0
            for k = 1, math.floor(3 / dt) do
                local now = k * dt
                local c = { x = 0, z = -1, jump = k == 2, held = now < held }
                if twice and math.abs(now - 0.4) < dt / 2 then c.jump = true end
                F.step(st, o, c, { on = y <= 0 and vy <= 0, vy = vy, room = true, side = 0, nx = 0, nz = 0 }, dt)
                if st.up then vy = st.up end
                vy -= st.g * dt
                y = math.max(y + vy * dt, 0)
                if y == 0 then vy = 0 end
                top = math.max(top, y)
            end
            return top, -st.vz
        end
        local high, v = jump(1 / 60, 9)
        local low = jump(1 / 60, 0.08)
        local twice = jump(1 / 60, 9, true)
        assert(high > 0.95 and high < 1.15, high)
        assert(low < high * 0.7 and twice > high * 1.5, `{low} {twice}`)
        assert(math.abs(v - 4.4) < 0.01, v)
        assert(math.abs(jump(1 / 144, 9) - high) < 0.06, jump(1 / 144, 9))
        assert(not pcall(F.options, { sped = 1 }, "test"))
    "#;
    play("feel", "", s, 1);
}

/// Bauteile aus der Szene: Eine Kugel liegt auf der Platte, die öffnet das Tor, ein Fass geht in der Explosion unter
#[test]
fn parts_work_together() {
    let scene = r#"
        [[entity]]
        name = "ball"
        pos = [0, 0.4, 0]
        mass = 5
        collider = { shape = "sphere", size = [0.3] }
        [[entity]]
        name = "plate"
        parts.switch = { by = "weight", reach = 0.8 }
        [[entity]]
        name = "gate"
        pos = [6, 0, 0]
        collider = { shape = "box", size = [1, 1, 0.1] }
        parts.door = { move = [0, 3, 0], secs = 0.5, needs = ["plate"] }
        [[entity]]
        name = "lift"
        pos = [12, 0, 0]
        parts.mover = { path = [[0, 0, 0], [0, 2, 0]], secs = 1, wait = 0.5 }
        [[entity]]
        name = "barrel"
        pos = [0, 0, 20]
        collider = { shape = "box", size = [0.3, 0.5, 0.3] }
        parts.health = { hp = 10, gone = 0 }
        [[entity]]
        name = "zone"
        parts.trigger = { radius = 1, who = "ball", sends = "rolled" }
    "#;
    let s = r#"
        parts = require("skald/parts")
        health = require("skald/health")
        rolled, dead = 0, ""
        on("rolled", function() rolled += 1 end)
        on("died", function(ev) dead ..= ev.who.name .. " " .. ev.kind end)
    "#;
    let a = game("parts", &[("scenes/s.toml", scene), ("scripts/s.luau", s)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 90);
    let n = |g: &mut Game, code: &str| g.eval(&format!("return {code}")).unwrap();
    assert_eq!(n(&mut g, "parts.of('plate', 'switch').on"), "true");
    assert_eq!((n(&mut g, "world:find('gate').pos.y"), n(&mut g, "rolled")), ("3".into(), "1".into()));
    assert_eq!(n(&mut g, "world:find('lift').pos.y > 1.9"), "true");
    g.eval("world:find('ball'):remove(); health.near(v3(0, 0.5, 21), 4, 50)").unwrap();
    run(&mut g, &a, 60);
    assert_eq!(n(&mut g, "world:find('gate').pos.y"), "0");
    assert_eq!((n(&mut g, "dead"), n(&mut g, "world:find('barrel') == nil")), ("barrel blast".into(), "true".into()));
}

#[test]
fn mistakes_in_parts_name_the_thing() {
    let bad = |parts: &str| {
        let scene = format!("[[entity]]\nname = \"gate\"\nparts.{parts}\n");
        let a = game("parts_bad", &[("scenes/s.toml", &scene), ("scripts/s.luau", "")]);
        Game::new(&a, "s", Default::default()).err().map(|e| format!("{e:#}")).unwrap_or_default()
    };
    for (parts, words) in [
        ("dor = {}", ["gate", "there is no part 'dor'"]),
        ("door = { mov = [0, 1, 0] }", ["gate", "mov"]),
        ("door = { secs = \"long\" }", ["gate", "secs"]),
        ("mover = {}", ["gate", "path"]),
    ] {
        let e = bad(parts);
        assert!(words.iter().all(|w| e.contains(w)), "{parts}: {e}");
    }
}

/// Ein Fahrer mit einem Platten holt sich an der Box einen neuen Reifen und fährt weiter
#[test]
fn a_puncture_ends_at_the_pit() {
    let track = r#"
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
    let scene = "track = \"ring\"\npreload = [\"gt\"]\n[[entity]]\npos = [0, -0.5, 0]\n\
                 collider = { shape = \"box\", size = [400, 0.5, 400] }";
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
    let a = game("box", &[("scenes/s.toml", scene), ("scripts/s.luau", script), ("tracks/ring.toml", track)]);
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
