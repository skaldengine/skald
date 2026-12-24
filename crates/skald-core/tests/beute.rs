//! Beute und Rucksack einer Partie: was hineingeht, Munition als Vorrat, tauschen, fallen lassen, und was eine Datei
//! falsch machen kann
mod hilfe;

use hilfe::{game, run};
use skald_core::script::Game;

const PARTY: &str = r#"
    local arms = require("skald/arms")
    local match = require("skald/match")
    local items = require("skald/match/items")
    local bag = require("skald/match/bag")
    local loot = require("skald/match/loot")
    local gear = require("skald/match/gear")
    arms.define("knife", { slot = 3, kind = "blade" })
    arms.define("gun", { slot = 1, magazine = 10, reserve = 50, damage = 20, rate = 600, hold = { model = "wurm" } })
    arms.define("cannon", { slot = 2, magazine = 4, reserve = 8, damage = 90, rate = 60, hold = { model = "wurm" } })
    local wrong = {}
    local function read(raw)
        wrong = {}
        raw.spawn = { { pos = { 0, 0, 0 } } }
        return match.make("t", raw, function(t) table.insert(wrong, t) end)
    end
    local RAW = {
        teams = {}, loadouts = { bare = { weapons = { "knife" } } },
        bag = { room = 3, places = 1, armour = 100, start = { patch = 1 } },
        items = {
            gun = { kind = "weapon", with = 2 }, cannon = { kind = "weapon" },
            shot = { kind = "ammo", fits = { "gun", "cannon" }, model = "wurm", n = 12, stack = 20 },
            patch = { kind = "heal", model = "wurm", amount = 30, most = 80, secs = 1, stack = 2 },
            sack = { kind = "room", model = "wurm", amount = 2 },
        },
    }
    -- Ein Schütze aus Zahlen: nur, was der Rucksack von ihm braucht
    local function man(key)
        local s = {
            arms = arms.hold({ "knife" }, 1), s = { armour = 0, yaw = 0 }, f = { hp = 40, max_hp = 100 }, kit = {},
            u = { has = function() return false end },
        }
        function s:drop(n) arms.drop(self.arms, n) end
        function s:take(slot) self.asked = slot end
        return { key = key, name = key, team = "", alive = true, s = s, e = { pos = v3(), alive = true } }
    end
    local function party(...)
        local g = { cfg = read(RAW), players = { ... }, locals = {}, s = { phase = "live", mode = {} } }
        assert(#wrong == 0, wrong[1])
        function g.side(_, p) return p.key end
        function g:dress(p) p.s.arms = arms.hold({ "knife" }, 1) end
        return g
    end
"#;

/// Das Modell steht in der Szene, damit es geladen ist
const SCENE: &str = "[[entity]]\nname = \"far\"\nmodel = \"wurm\"\npos = [90, 0, 0]\n";

fn holds(name: &str, code: &str) {
    let s = format!("{PARTY}\n{code}");
    let a = game(name, &[("scenes/s.toml", SCENE), ("scripts/s.luau", &s)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 2);
}

#[test]
fn a_bag_has_room_for_so_much() {
    holds(
        "beute_platz",
        r#"
        local c = read(RAW)
        assert(#wrong == 0, wrong[1])
        assert(c.items.gun.title == "gun" and c.items.gun.model == "wurm" and c.items.gun.worth == 200)
        assert(c.uses[1] == "patch" and #c.uses == 1)
        -- 25 Schuss belegen zwei Plätze, im zweiten ist noch Luft
        local have = { shot = 25 }
        assert(items.used(c, have) == 2 and items.space(c, have, 3, "shot") == 35)
        assert(items.space(c, have, 3, "patch") == 2 and items.space(c, have, 2, "patch") == 0)
        assert(items.space(c, have, 2, "shot") == 15)
        -- Was nie vorkommen soll, kommt nie
        c.items.shot.odds, c.items.patch.odds = 0, 3
        assert(items.draw(c, { "shot", "patch" }, 0) == "patch" and items.draw(c, { "shot", "patch" }, 0.999) == "patch")
        "#,
    );
}

#[test]
fn ammunition_in_the_bag_is_the_reserve() {
    holds(
        "beute_vorrat",
        r#"
        local p = man("a")
        local g = party(p)
        bag.fresh(g, p)
        assert(bag.count(p, "patch") == 1 and p.s.armour == 100)
        assert(bag.takes(g, p, "shot", 12, false) == 0, "takes ammunition for a gun he does not have")
        assert(bag.takes(g, p, "gun", 1, false) == 1)
        bag.take(g, p, "gun", 1, 3)
        local a = p.s.arms
        assert(a.mags[2] == 3 and a.stock[2] == 0 and p.s.asked == 1)
        bag.take(g, p, "shot", 12)
        assert(a.stock[2] == 12)
        -- Nachgeladen: sieben fehlen im Vorrat, also auch im Rucksack
        a.mags[2], a.stock[2] = 10, 5
        bag.step(g, p, 0.1)
        assert(bag.count(p, "shot") == 5)
        -- Ein Platz für Gefundenes: Die neue kommt an die Stelle der alten, und die liegt mit ihrem Magazin da
        assert(bag.takes(g, p, "cannon", 1, false) == 0 and bag.takes(g, p, "cannon", 1, true) == 1)
        local old = bag.take(g, p, "cannon", 1)
        assert(old.name == "gun" and old.mag == 10)
        assert(table.concat(a.list, ",") == "knife,cannon" and a.mags[2] == 4 and a.stock[2] == 5)
        -- Alles fällt, und im nächsten Leben ist die Ausrüstung wieder die von vorher
        local all = bag.empty(g, p)
        assert(#all == 3 and all[1].name == "cannon" and all[3].name == "shot" and all[3].n == 5)
        bag.fresh(g, p)
        assert(table.concat(p.s.arms.list, ",") == "knife" and bag.count(p, "shot") == 0)
        "#,
    );
}

#[test]
fn using_something_takes_time() {
    holds(
        "beute_nutzen",
        r#"
        local p = man("a")
        local g = party(p)
        bag.fresh(g, p)
        assert(bag.use(g, p, "patch") and p.s.busy and not bag.use(g, p, "patch"))
        bag.step(g, p, 0.6)
        assert(p.s.f.hp == 40)
        -- Der Finger am Abzug bricht ab
        p.s.arms.held = true
        bag.step(g, p, 0.1)
        p.s.arms.held = false
        assert(not p.s.busy and bag.count(p, "patch") == 1)
        bag.use(g, p, "patch")
        bag.step(g, p, 0.6)
        bag.step(g, p, 0.6)
        assert(p.s.f.hp == 70 and bag.count(p, "patch") == 0 and not p.s.busy)
        -- Mehr als 80 gibt es damit nicht
        p.bag.items.patch = 2
        bag.use(g, p, "patch")
        bag.step(g, p, 1.1)
        assert(p.s.f.hp == 80 and not bag.use(g, p, "patch"))
        "#,
    );
}

#[test]
fn what_lies_around_is_picked_up_and_dropped() {
    holds(
        "beute_liegt",
        r#"
        local p = man("a")
        local g
        function start()
            g = party(p)
            loot.begin(g)
            bag.fresh(g, p)
            loot.put(g, { name = "gun", n = 1, mag = 6 }, v3(0.5, 0, 0))
            loot.put(g, { name = "shot", n = 100 }, v3(-0.5, 0, 0))
            loot.put(g, { name = "sack", n = 1 }, v3(9, 0, 0))
            for _ = 1, 3 do
                loot.step(g, 0.2)
            end
            -- Zwei Plätze waren frei, der Rest bleibt liegen
            assert(p.s.arms.mags[2] == 6 and bag.count(p, "shot") == 40, `{bag.count(p, "shot")} rounds`)
            assert(#g.lies == 2 and g.lies[1].n == 60)
            -- Was er hinwirft, hebt er nicht gleich wieder auf
            assert(loot.toss(g, p, "shot", 12))
            loot.step(g, 0.2)
            assert(bag.count(p, "shot") == 40 or bag.count(p, "shot") == 28)
            -- Der größere Rucksack macht Platz
            p.e.pos = v3(9, 0, 0)
            loot.step(g, 0.2)
            assert(bag.room(g, p) == 5)
            local before = #g.lies
            emit("match:leave", { p = p })
            loot.clear(g)
            assert(#g.lies == 0 and before >= 2)
        end
        "#,
    );
}

#[test]
fn others_follow_the_list_of_the_server() {
    holds(
        "beute_liste",
        r#"
        local p = man("a")
        local s = p.s
        s.arms = arms.hold({ "knife", "gun" }, 1)
        s.arms.at, s.arms.mags[2], s.arms.stock[2] = 2, 4, 30
        assert(not gear.wear(s, "knife,gun") and not gear.wear(s, ""))
        assert(gear.wear(s, "gun,cannon"))
        assert(s.arms.at == 1 and s.arms.mags[1] == 4 and s.arms.stock[1] == 30 and s.arms.mags[2] == 4)
        assert(not gear.wear(s, "gun,cannon"))
        -- Was er in der Hand hatte, ist fort
        assert(gear.wear(s, "knife") and s.arms.at == 1 and #s.arms.mags == 1)
        "#,
    );
}

#[test]
fn a_wrong_file_is_reported() {
    holds(
        "beute_datei",
        r#"
        local function says(raw, text)
            read(raw)
            assert(#wrong == 1 and string.find(wrong[1], text, 1, true), wrong[1] or "no error")
        end
        says({ items = { a = { kind = "heal" } } }, "items.a: needs a model")
        says({ items = { a = { kind = "ammo", model = "wurm" } } }, "fits = [")
        says({ items = { a = { kind = "heal", model = "wurm" } }, loot = { { of = { "b" } } } }, "there is no [items.b]")
        says({ loot = { {} } }, "needs at least one [items.<name>]")
        says({ items = { gun = { kind = "weapon" } }, bag = { start = { gun = 1 } } }, "belong into loadouts")
        "#,
    );
}
