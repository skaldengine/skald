//! Jemand verlässt die Partie mitten in der Runde: Ladung, Zone und Punkte, mit einem Spiel aus reinen Zahlen
mod hilfe;

use hilfe::game;
use skald_core::script::Game;

/// Eine Partie, wie die Spielarten sie sehen, und zwei Leute
const BASE: &str = r#"
    local modes = require("skald/match").modes
    local function man(key, team, x)
        local e = { pos = v3(x, 0, 0), alive = true }
        return { key = key, team = team, alive = true, points = 0, e = e, s = {} }
    end
    local function new(teams, players)
        local g = { players = players, won = nil, given = {}, cfg = {
            teams = teams, attack = "red", take = 1, zone_mode = "all", turn = 60, recall = 9,
            bomb = { model = "", plant = 1, defuse = 1, fuse = 30, radius = 9, damage = 100 },
            site = { { name = "A", pos = v3(50, 0, 0), size = v3(4, 3, 4) } },
            zone = { { name = "Hall", pos = v3(), size = v3(8, 3, 8) } },
        }, s = { phase = "live", mode = {}, score = {} } }
        function g:side(p) return if #teams > 0 then p.team else p.key end
        function g:win(side) self.won = side end
        function g:award(who, n) table.insert(self.given, { if type(who) == "string" then who else who.key, n }) end
        function g:alive_in(side)
            local n = 0
            for _, p in self.players do
                if p.alive and self:side(p) == side then n += 1 end
            end
            return n
        end
        return g
    end
    local TEAMS = { { name = "red" }, { name = "blue" } }
"#;
fn check(name: &str, code: &str) {
    let s = format!("{BASE}{code}");
    let a = game(name, &[("scenes/s.toml", ""), ("scripts/s.luau", &s)]);
    Game::new(&a, "s", Default::default()).unwrap();
}

#[test]
fn the_charge_stays_where_its_carrier_left() {
    check(
        "geht_ladung",
        r#"
        local a, b, c = man("a", "red", 7), man("b", "red", 20), man("c", "blue", 40)
        local g = new(TEAMS, { a })
        a.s.busy = true
        modes.bomb.begin(g)
        assert(g.s.mode.by == "a" and not a.s.busy, "nobody begins a round with busy hands")
        g.players = { b, c }
        modes.bomb.left(g, a)
        modes.bomb.tick(g, 0.1)
        assert(g.s.mode.state == "lost" and dist(g.s.mode.pos, v3(7, 0, 0)) < 0.01, "it lies where he was")
        b.e.pos = v3(7, 0, 0.5)
        modes.bomb.tick(g, 0.1)
        assert(g.s.mode.by == "b" and b.s.carries == "bomb" and g.won == nil)
        -- Fällt er beim Legen, sind seine Hände danach wieder frei
        b.e.pos, b.s.using = v3(50, 0, 0), true
        modes.bomb.tick(g, 0.1)
        assert(b.s.busy)
        b.alive = false
        modes.bomb.tick(g, 0.1)
        assert(not b.s.busy and g.won == "blue")
    "#,
    );
}

#[test]
fn nobody_who_left_keeps_a_zone() {
    check(
        "geht_zone",
        r#"
        local a, b = man("a", "", 0), man("b", "", 90)
        local g = new({}, { a, b })
        modes.zone.begin(g)
        for _ = 1, 30 do
            modes.zone.tick(g, 0.1)
        end
        assert(g.s.mode.zones[1].owner == "a" and #g.given > 0)
        g.players, g.given = { b }, {}
        modes.zone.left(g, a)
        for _ = 1, 30 do
            modes.zone.tick(g, 0.1)
        end
        assert(g.s.mode.zones[1].owner == "" and #g.given == 0)
    "#,
    );
}

#[test]
fn a_grenade_of_somebody_who_left_is_not_an_own_fault() {
    check(
        "geht_granate",
        r#"
        local a = man("a", "red", 0)
        local g = new(TEAMS, { a })
        modes.deathmatch.kill(g, a, nil, { by = { gone = true } })
        assert(#g.given == 0)
        modes.deathmatch.kill(g, a, nil, {})
        assert(g.given[1][1] == "a" and g.given[1][2] == -1)
    "#,
    );
}
