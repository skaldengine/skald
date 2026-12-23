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
