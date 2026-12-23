//! `skald/match` auf großen Karten: wo jemand wiederkommt und welche Zone ein Testspieler sich vornimmt
mod hilfe;

use hilfe::game;
use skald_core::script::Game;

const HEAD: &str = r#"
    local desc, spawns = require("skald/match/desc"), require("skald/match/spawns")
    local modes = require("skald/match/modes")
    local function text(t) error(t, 0) end
    local raw = {
        mode = "zone", ground = true,
        spawn = { { team = "red", pos = { 0, 1, 0 } }, { team = "blue", pos = { 0, 0, 200 } },
                  { zone = "B", pos = { 0, 0, 100 } } },
        zone = { { name = "A", pos = { 0, 0, 50 } }, { name = "B", pos = { 0, 0, 100 } } },
    }
    local zones = { { owner = "", by = "", k = 0, busy = false }, { owner = "", by = "", k = 0, busy = false } }
    local G = {}
    G.__index = G
    function G:side(p) return p.team end
    function G:rank(p) return p.rank end
    local g = setmetatable({
        cfg = desc.settle(desc.make("big", raw, text)), players = {}, deaths = {},
        s = { phase = "live", mode = { zones = zones } },
    }, G)
"#;

fn runs(name: &str, code: &str) {
    let s = format!("{HEAD}{code}");
    let a = game(name, &[("scenes/s.toml", ""), ("scripts/s.luau", &s)]);
    Game::new(&a, "s", Default::default()).unwrap();
}

#[test]
fn who_holds_a_zone_comes_back_there() {
    runs(
        "karte_zone",
        r#"
        local red, blue = { team = "red", rank = 1 }, { team = "blue", rank = 1 }
        local function z(p) return spawns.pick(g, p).pos.z end
        assert(z(red) == 0 and z(blue) == 200)
        zones[2].owner = "red"
        assert(z(red) == 100 and z(blue) == 200)
        -- Umkämpft: lieber von zu Hause
        zones[2].busy = true
        assert(z(red) == 0)
        assert(math.abs(g.cfg.spawn[1].pos.y - world:ground(0, 0) - 1) < 0.001)
        raw.spawn[3].zone = "C"
        local ok, why = pcall(desc.make, "big", raw, text)
        assert(not ok and string.find(why, "no [[zone]]", 1, true), why)
        "#,
    );
}

#[test]
fn some_guard_and_the_others_move_on() {
    runs(
        "karte_ziel",
        r#"
        zones[1].owner = "red"
        local at = {}
        for rank = 1, 8 do
            local p = { team = "red", rank = rank, e = { pos = v3(0, 0, 50) } }
            local n = modes.zone.goal(g, p).pos.z
            at[n] = (at[n] or 0) + 1
        end
        assert(at[50] == 2 and at[100] == 6, `{at[50]} guard, {at[100]} attack`)
        "#,
    );
}

#[test]
fn who_leaves_the_map_has_some_seconds_and_then_gets_hurt() {
    runs(
        "karte_rand",
        r#"
        local bounds = require("skald/match/bounds")
        raw.bounds = { area = { -20, -20, 20, 220 }, seconds = 2, damage = 10 }
        g.cfg = desc.make("big", raw, text)
        local lost, told = 0, {}
        local s = { hurt = function(_, n) lost += n end, eye = function() return v3() end }
        local p = { alive = true, team = "red", rank = 1, e = { pos = v3(0, 0, 0) }, s = s }
        g.players, g.locals = { p }, { p }
        on("match:bounds", function(ev) table.insert(told, ev.out) end)
        local function go(secs, x)
            p.e.pos = v3(x, 0, 0)
            for _ = 1, secs * 10 do bounds.step(g, 0.1) end
        end
        go(1, 0)
        assert(p.out == nil and lost == 0)
        go(1.5, 30)
        assert(math.abs(p.out - 0.5) < 0.01 and lost == 0, p.out)
        -- Kurz hinein gibt nur einen Teil der Zeit zurück
        go(0.2, 0)
        assert(p.out < 1)
        go(1.5, 30)
        assert(p.out == 0 and lost > 0)
        lost = 0
        go(4, 30)
        assert(math.abs(lost - 40) <= 5, lost)
        go(2, 0)
        assert(p.out == nil and #told == 2 and told[1] and not told[2])
        -- Ein Testspieler dreht um und sucht sich nichts da draußen
        p.e.pos = v3(30, 0, 0)
        assert(bounds.keep(g, p, nil).pos.x == 17)
        p.e.pos = v3(0, 0, 0)
        assert(bounds.keep(g, p, { pos = v3(0, 0, 400) }).pos.z == 218)
        raw.bounds.area[4] = 150
        local ok, why = pcall(desc.make, "big", raw, text)
        assert(not ok and string.find(why, "[[spawn]] 2 lies 50.0 m outside", 1, true), why)
        "#,
    );
}

/// Ein Boden mit einem Klotz und einer Kammer ohne Tür
const ROOM: &str = r#"
[nav]
area = [-12, -12, 12, 12]
[[entity]]
name = "floor"
pos = [0, -1, 0]
collider = { shape = "box", size = [12, 1, 12] }
[[entity]]
name = "block"
pos = [5, 1.5, 0]
collider = { shape = "box", size = [1, 1.5, 1] }
[[entity]]
name = "north"
pos = [-6, 1.5, -7.7]
collider = { shape = "box", size = [1.9, 1.5, 0.2] }
[[entity]]
name = "south"
pos = [-6, 1.5, -4.3]
collider = { shape = "box", size = [1.9, 1.5, 0.2] }
[[entity]]
name = "west"
pos = [-7.7, 1.5, -6]
collider = { shape = "box", size = [0.2, 1.5, 1.9] }
[[entity]]
name = "east"
pos = [-4.3, 1.5, -6]
collider = { shape = "box", size = [0.2, 1.5, 1.9] }
"#;

#[test]
fn places_nobody_can_use_are_found_with_a_better_one_nearby() {
    use glam::Vec3;
    use skald_core::ai::Place;
    let a = game("karte_platz", &[("scenes/s.toml", ROOM), ("scripts/s.luau", "")]);
    let g = Game::new(&a, "s", Default::default()).unwrap();
    let at = |x: f32, y: f32, z: f32| Place { pos: Vec3::new(x, y, z), ..Default::default() };
    let all = [
        at(0.0, 0.0, 0.0),
        at(0.0, 0.0, 4.0),
        Place { size: Vec3::new(6.0, 3.0, 6.0), ..at(5.0, 0.0, 0.0) },
        at(5.0, 0.0, 0.0),
        at(-6.0, 0.0, -6.0),
        at(0.0, 2.5, 0.0),
        Place { radius: 1.6, ..at(-3.6, 0.0, -6.0) },
        Place { radius: 1.6, ..at(0.0, 0.0, 6.0) },
    ];
    let w = g.world.borrow();
    let d = w.ai.nav.as_ref().unwrap().doubt(&all, true);
    let what: Vec<&str> = d.iter().map(|d| d.as_ref().map_or("", |d| &d.what[..])).collect();
    for k in [0, 1, 2, 7] {
        assert_eq!(what[k], "", "place {k}");
    }
    assert!(what[3].contains("solid") && what[4].contains("nobody gets from there"), "{what:?}");
    assert!(what[5].contains("hangs 2.") && what[6].contains("radius = 0.4 fits"), "{what:?}");
    // Der freie Ort liegt neben dem Klotz und nicht auf ihm, und vor der Kammer statt in ihr
    let free = |k: usize| d[k].as_ref().and_then(|d| d.free).unwrap();
    let beside = free(3) - Vec3::new(5.0, 0.0, 0.0);
    assert!(beside.y.abs() < 0.2 && (1.2..2.0).contains(&beside.length()), "{beside}");
    let out = free(4) - Vec3::new(-6.0, 0.0, -6.0);
    assert!(out.x.abs().max(out.z.abs()) > 1.9 && out.length() < 4.0, "{out}");
}

/// Deckung kommt aus dem, was herumsteht, und verschwindet mit ihm
#[test]
fn cover_is_found_behind_things_and_goes_with_them() {
    let low = "[[entity]]\npos = [0, 0.6, 6]\ncollider = { shape = \"box\", size = [1, 0.6, 0.5] }\n";
    let a = game("karte_deckung", &[("scenes/s.toml", &format!("{ROOM}{low}")), ("scripts/s.luau", "")]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    g.eval("nav:cover()").unwrap();
    let ask = "local c = nav:cover({ from = v3(1, 0, 0), against = v3(10.5, 0, 0), radius = 6, shoot = true })[1]\n";
    let r = g.eval(&format!("{ask}return c and `{{c.dir.x > 0.9}} {{c.low}} {{c.left or c.right}} {{c.pos.x < 4}}`"));
    assert_eq!(r.unwrap(), "true false true true");
    // Eine halbhohe Kiste: ducken. Von ihrer anderen Seite schützt sie nicht
    let low = "local c = nav:cover({ from = v3(0, 0, 4), against = v3(0, 0, 11), radius = 4 })[1]\n";
    let r = g.eval(&format!("{low}return c and `{{c.low}} {{c.pos.z < 6}} {{c.dir.z > 0.9}}`"));
    assert_eq!(r.unwrap(), "true true true");
    g.eval("world:find('block'):remove()").unwrap();
    for _ in 0..120 {
        g.tick(&a, skald_core::input::Input { dt: 1.0 / 60.0, ..Default::default() }, [1920, 1080]).unwrap();
    }
    assert_eq!(g.eval(&format!("{ask}return c == nil")).unwrap(), "true");
}
