//! Wer beim Server auffällt: gute Schützen nicht, wer nie danebenschießt, nur Köpfe trifft oder herumzuckt, schon
mod hilfe;

use hilfe::game;
use skald_core::script::Game;

const RANGE: &str = r#"
    local arms = require("skald/arms")
    local fair = require("skald/match/fair")
    arms.define("gun", { slot = 1, magazine = 10, reserve = 50, damage = 20, rate = 600 })
    arms.define("shotgun", { slot = 1, magazine = 10, reserve = 50, damage = 9, pellets = 9, rate = 60 })
    local told = {}
    on("match:suspect", function(ev) table.insert(told, `{ev.p.name} {ev.why}`) end)
    -- Ein Mensch aus Zahlen, der schießt, trifft und sich dreht
    local function man(name)
        local p = { key = name, name = name, alive = true, s = { s = { yaw = 0 }, arms = { shots = 0 } } }
        p.s.p = p
        return p
    end
    local foe = man("foe")
    local function shoot(p, weapon, n, hits, heads)
        -- Treffer und Köpfe gleichmäßig verteilt, sonst fiele schon der Anfang auf
        local function step(i, part, of) return math.floor(i * part / of) end
        for i = 1, n do
            local hit = step(i, hits, n) > step(i - 1, hits, n)
            local k = step(i, hits, n)
            local head = hit and step(k, heads, hits) > step(k - 1, heads, hits)
            p.s.arms.shots += 1
            emit("fire", { s = p.s, weapon = weapon })
            -- Ein Schuss durch zwei hindurch
            for _ = 1, if hit then 2 else 0 do
                emit("hurt", { s = foe.s, by = p.s, weapon = weapon, zone = if head then "head" else nil })
            end
        end
    end
    local function row(name)
        for _, x in fair.report() do
            if x.name == name then return x end
        end
        return nil
    end
"#;

fn holds(name: &str, code: &str) {
    let s = format!("{RANGE}\n{code}");
    let a = game(name, &[("scenes/s.toml", ""), ("scripts/s.luau", &s), ("net.toml", "")]);
    Game::new(&a, "s", Default::default()).unwrap();
}

#[test]
fn only_who_aims_better_than_a_person_stands_out() {
    holds(
        "fair_zielen",
        r#"
        local good, sure, bot = man("good"), man("sure"), man("bot")
        bot.bot = {}
        local g = { players = { good, sure, bot, foe } }
        -- Ohne `fair` zählt niemand
        shoot(sure, "gun", 200, 200, 200)
        assert(#told == 0 and #fair.report() == 0)
        fair.start(g)
        shoot(good, "gun", 150, 80, 20)
        shoot(good, "shotgun", 150, 150, 150)
        shoot(bot, "gun", 150, 150, 150)
        assert(#told == 0, told[1])
        local x = row("good")
        assert(x.shots == 150 and x.hits == 80 and x.heads == 20 and row("bot") == nil, `{x.shots} {x.hits}`)
        shoot(sure, "gun", 100, 100, 100)
        table.sort(told)
        assert(#told == 2 and told[1] == "sure heads" and told[2] == "sure hits", table.concat(told, ", "))
        -- Jeder Grund nur einmal, und wer geht, bleibt im Bericht
        shoot(sure, "gun", 100, 100, 100)
        emit("match:leave", { p = sure })
        emit("match:leave", { p = good })
        assert(#told == 2 and row("sure").why.hits and row("good") == nil)
        fair.stop()
        shoot(good, "gun", 200, 200, 200)
        assert(#told == 2)
        "#,
    );
}
#[test]
fn a_jerk_before_each_kill_stands_out() {
    holds(
        "fair_zucken",
        r#"
        local calm, wild = man("calm"), man("wild")
        local g = { players = { calm, wild, foe } }
        fair.start(g, { kills = 4 })
        local function kill(p, turn)
            fair.step(g, 1 / 60)
            p.s.s.yaw = (p.s.s.yaw + turn) % 360
            emit("match:kill", { p = foe, by = p, weapon = "gun" })
            p.s.s.yaw = (p.s.s.yaw - turn) % 360
        end
        for _ = 1, 6 do
            -- Über die Naht bei 360 Grad hinweg ist es nur eine kleine Drehung
            kill(calm, -20)
            kill(wild, 170)
        end
        assert(#told == 1 and told[1] == "wild snaps", table.concat(told, ", "))
        assert(row("calm").kills == 6 and row("calm").snaps == 0 and row("wild").snaps == 6)
        local ok, why = pcall(fair.start, g, { kilsl = 4 })
        assert(not ok and string.find(why, "kilsl", 1, true))
        "#,
    );
}
