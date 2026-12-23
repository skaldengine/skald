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
