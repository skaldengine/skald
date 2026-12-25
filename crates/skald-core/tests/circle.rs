mod support;

use skald_core::script::Game;
use support::game;

const MAN: &str = r#"
    local ring = require("skald/match/ring")
    local match = require("skald/match")
    local function man(key, x)
        local p = { key = key, team = "", alive = true, e = { pos = v3(x, 0, 0), alive = true }, took = 0, points = 0 }
        p.s = { eye = function() return p.e.pos end, hurt = function(_, n) p.took += n end }
        return p
    end
    local function party(rows, players)
        local g = {
            players = players, s = { phase = "live", mode = {} },
            cfg = { ring = rows, bounds = { area = { -30, -40, 30, 40 } }, teams = {}, spawn = { { pos = v3() } } },
        }
        function g.side(_, p) return p.key end
        function g:win(side, why) self.won, self.why = side or "nobody", why end
        return g
    end
    local function let(g, secs)
        for _ = 1, secs * 10 do
            ring.step(g, 0.1)
        end
    end
"#;

fn holds(name: &str, code: &str) {
    let s = format!("{MAN}\n{code}");
    let a = game(name, &[("scenes/s.toml", ""), ("scripts/s.luau", &s)]);
    Game::new(&a, "s", Default::default()).unwrap();
}

#[test]
fn the_circle_waits_closes_and_stays() {
    holds(
        "circle_course",
        r#"
        local near, far = man("a", 0), man("b", 45)
        local g = party({ { wait = 10, close = 10, radius = 20, damage = 4 }, { wait = 5, close = 0, radius = 2,
            damage = 10 } }, { near, far })
        ring.begin(g)
        local s = g.s.ring
        assert(s.r0 == 50 and s.r1 == 20 and dist(s.to, s.from) <= 30.01)
        near.e.pos = s.to
        let(g, 9)
        assert(not s.closing and far.took == 0)
        let(g, 6)
        assert(s.closing)
        local _, r = ring.now(s)
        assert(r > 20 and r < 50, `radius {r}`)
        let(g, 6)
        s = g.s.ring
        assert(s.i == 2 and s.r0 == 20 and dist(s.to, s.from) <= 18.01)
        near.e.pos, far.e.pos = s.to, s.from + v3(200, 0, 0)
        let(g, 10)
        s = g.s.ring
        assert(s.i == 3 and s.r0 == 2 and s.left == math.huge)
        local before = far.took
        let(g, 10)
        assert(near.took == 0 and math.abs(far.took - before - 100) < 6, `{near.took} {far.took - before}`)
        ring.begin(g)
        g.s.phase = "freeze"
        let(g, 60)
        assert(g.s.ring.i == 1 and g.s.ring.left == 10)
        "#,
    );
}

#[test]
fn bots_leave_in_time_for_the_next_circle() {
    holds(
        "circle_goal",
        r#"
        local p = man("a", 0)
        local g = party({ { wait = 60, close = 10, radius = 10, damage = 4 } }, { p })
        ring.begin(g)
        local s = g.s.ring
        s.to, s.left = v3(20, 0, 0), 60
        local want = { pos = v3(-8, 0, 0), radius = 2, use = true }
        assert(ring.keep(g, p, want) == want)
        s.left = 5
        local now = ring.keep(g, p, want)
        assert(now.urgent and not now.run and dist(now.pos, s.to) <= 10)
        assert(dist(ring.keep(g, p, nil).pos, now.pos) < 0.001, "he changes his mind every time")
        p.e.pos = v3(18, 0, 0)
        local kept = ring.keep(g, p, want)
        assert(dist(kept.pos, s.to) <= 10 and kept.use == nil and want.use)
        p.e.pos = v3(70, 0, 0)
        assert(ring.keep(g, p, want).run)
        "#,
    );
}

#[test]
fn everybody_gets_a_place() {
    holds(
        "circle_room",
        r#"
        local V = match.modes.survivor
        local a, b, c, d = man("a", 0), man("b", 0), man("c", 0), man("d", 0)
        local g = party({}, { a, b, c, d })
        local function down(p, by)
            p.alive = false
            V.kill(g, p, by)
        end
        V.begin(g)
        V.tick(g)
        assert(g.s.mode.standing == 4 and g.s.mode.of == 4 and not g.won)
        down(b, a)
        down(c, a)
        V.tick(g)
        assert(V.placed(g, "b") == 3 and V.placed(g, "c") == 3 and V.placed(g, "a") == nil)
        local late = man("e", 0)
        table.insert(g.players, late)
        V.tick(g)
        assert(not g.won and g.s.mode.standing == 2)
        down(d, nil)
        down(a, nil)
        V.tick(g)
        assert(g.won == "a" and V.placed(g, "a") == 1 and V.placed(g, "d") == 2 and a.points == 2)
        "#,
    );
}

#[test]
fn a_wrong_circle_is_reported() {
    holds(
        "circle_file",
        r#"
        local wrong = {}
        local function read(raw)
            wrong = {}
            raw.spawn = { { pos = { 0, 0, 0 } } }
            return match.make("t", raw, function(t) table.insert(wrong, t) end)
        end
        read({ mode = "survivor", ring = { { radius = 10 } } })
        assert(#wrong == 1 and string.find(wrong[1], "needs [bounds] area", 1, true), wrong[1])
        read({ mode = "survivor", bounds = { area = { -9, -9, 9, 9 } }, ring = { { radius = 9 }, { radius = 9 } } })
        assert(#wrong == 1 and string.find(wrong[1], "[[ring]] 2: radius = 9", 1, true), wrong[1])
        local c = read({ mode = "survivor", bounds = { area = { -9, -9, 9, 9 } }, ring = { { radius = 9 } } })
        assert(#wrong == 0 and c.respawn == -1 and c.score == 0 and c.ring[1].damage == 5)
        "#,
    );
}
