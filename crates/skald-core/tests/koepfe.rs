//! Verhalten aus Textdateien, soweit es ohne Figur und ohne Wegenetz auskommt: Vorbilder, Bausteine, Bedingungen,
//! Fehlermeldungen. Alles andere prüft der Testspieler `ki` im Labor.
#[allow(dead_code)]
mod hilfe;

use hilfe::{game, run};
use skald_core::script::Game;

const CAPTAIN: &str = r#"
like = "soldier"
hp = 90
drop = ["retreat"]
[tactics]
flankers = 2
[[do]]
what = "fetch_help"
at = "bell"
hurt = 0.5
"#;
const SOLDIER: &str = r#"
like = "guard"
team = "fort"
hp = 40
speed = 4.6
[senses]
range = 30
[tactics]
morale = 0.4
[[attacks]]
clip = "hit"
damage = 12
reach = [0.8, 2]
[[do]]
what = "play"
sends = "yawn"
when = "calm"
cooldown = 5
"#;

#[test]
fn a_mind_builds_on_another() {
    let s = r#"
        local minds = require("skald/ai/minds")
        local kind, o = minds.read("captain")
        assert(kind == "guard" and o.team == "fort" and o.hp == 90 and o.speed == 4.6)
        assert(o.tactics.flankers == 2 and o.tactics.morale == 0.4 and o.senses.range == 30)
        assert(#o["do"] == 2 and o["do"][1].what == "play" and o["do"][2].at == "bell" and o.like == nil)
        -- Das Vorbild bleibt, wie es war
        local _, base = minds.read("soldier")
        assert(#base["do"] == 1 and base.hp == 40 and base.tactics.flankers == nil)
        local _, own = minds.merged("captain", { hp = 5, senses = { fov = 90 } }, "test")
        assert(own.hp == 5 and own.senses.fov == 90 and own.senses.range == 30)
        assert(minds.read("beast") == "beast")
    "#;
    let files = [
        ("scenes/s.toml", ""),
        ("scripts/s.luau", s),
        ("minds/captain.toml", CAPTAIN),
        ("minds/soldier.toml", SOLDIER),
    ];
    let a = game("minds", &files);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 1);
}

/// Ein Ding aus der Szene, das nur aus Bausteinen besteht: ruft alle halbe Sekunde, wenn der Schalter an ist
#[test]
fn blocks_run_under_their_conditions() {
    let scene = r#"
        [[entity]]
        name = "beacon"
        parts.mind = { is = "beacon", team = "sea" }
    "#;
    let beacon = r#"
        [[do]]
        what = "play"
        name = "call"
        sends = "ping"
        secs = 0.5
        needs = ["lamp"]
        [[do]]
        what = "play"
        name = "night"
        sends = "never"
        want = 0.9
        hours = [22, 4]
    "#;
    let s = r#"
        ai = require("skald/ai")
        parts = require("skald/parts")
        pings, never = 0, 0
        on("ping", function(ev) pings += 1 assert(ev.who.name == "beacon" and ev.me.kind == "beacon") end)
        on("never", function() never += 1 end)
    "#;
    let a = game("blocks", &[("scenes/s.toml", scene), ("scripts/s.luau", s), ("minds/beacon.toml", beacon)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let n = |g: &mut Game, code: &str| g.eval(&format!("return {code}")).unwrap();
    run(&mut g, &a, 60);
    assert_eq!((n(&mut g, "pings"), n(&mut g, "world:find('beacon').team")), ("0".into(), "sea".into()));
    assert!(n(&mut g, "ai.who('beacon').options[1].why").contains("lamp is off"));
    // Datei und Zeile: Beide Regeln nennen ihre, und von der, die läuft, steht sie auch oben
    let at =
        "local t = {} for _, o in ai.who('beacon').options do t[o.name] = o.at end return t.call .. ' ' .. t.night";
    assert_eq!(g.eval(at).unwrap(), "minds/beacon.toml:2 minds/beacon.toml:8");
    assert_eq!(n(&mut g, "ai.who('beacon').file"), "minds/beacon.toml");
    g.eval("parts.signal('lamp', true)").unwrap();
    run(&mut g, &a, 180);
    assert_eq!(n(&mut g, "ai.who('beacon').at"), "minds/beacon.toml:2");
    let pings: f32 = n(&mut g, "pings").parse().unwrap();
    assert!((3.0..=6.0).contains(&pings), "{pings}");
    g.eval("ai.spots.hour = 23").unwrap();
    run(&mut g, &a, 60);
    assert_ne!(n(&mut g, "never"), "0");
    g.eval("parts.remove(world:find('beacon'), 'mind')").unwrap();
    assert_eq!(n(&mut g, "ai.of(world:find('beacon')) == nil and #ai.list == 0"), "true");
}

/// Kämpfer werden über ein Verzeichnis gefunden. Es muss auch stimmen, wenn jemand die Liste selbst ändert
#[test]
fn fighters_are_found_whatever_happens_to_the_list() {
    let s = r#"
        local combat = require("skald/combat")
        local a, b, c = world:spawn({ name = "a" }), world:spawn({ name = "b" }), world:spawn({ name = "c" })
        local f, g = combat.fighter(a, { hp = 1 }), combat.fighter(b, { hp = 1 })
        assert(combat.of(a) == f and combat.of(b) == g and combat.of(c) == nil and combat.of(nil) == nil)
        assert(combat.fighter(c, { hp = 1 }) == combat.of(c))
        -- Weg und gleich ein neuer für dasselbe Ding: Die Liste ist so lang wie vorher
        table.remove(combat.list, table.find(combat.list, f))
        local new = combat.fighter(a, { hp = 2 })
        assert(combat.of(a) == new and combat.of(b) == g)
        table.remove(combat.list, table.find(combat.list, g))
        assert(combat.of(b) == nil and combat.of(a) == new)
        combat.clear()
        assert(combat.of(a) == nil and combat.fighter(b, { hp = 1 }) == combat.of(b))
    "#;
    let a = game("fighters", &[("scenes/s.toml", ""), ("scripts/s.luau", s)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 1);
}

/// Drei wollen zuschlagen, zwei dürfen, und ein Schlag dauert länger, als eine Marke ohne Nachfragen gilt
#[test]
fn a_turn_lasts_as_long_as_the_blow() {
    let one = |n: u32| format!("[[entity]]\nname = \"m{n}\"\n");
    let scene = format!("[[entity]]\nname = \"foe\"\n{}{}{}", one(1), one(2), one(3));
    let s = r#"
        ai = require("skald/ai")
        busy, most, blows, last, close = 0, 0, 0, -9, 9
        local foe = world:find("foe")
        local strike = {
            name = "strike",
            lock = true,
            want = function(me) return if ai.ask(me, foe, "melee") then 1 else 0, "waits for a turn" end,
            run = function(me)
                ai.hold(me)
                ai.space(me, foe, "melee")
                close, last = math.min(close, time.now - last), time.now
                busy, blows = busy + 1, blows + 1
                most = math.max(most, busy)
                wait(2)
                busy -= 1
            end,
            exit = ai.free,
        }
        for n = 1, 3 do
            ai.mind(world:find("m" .. n), { options = { strike } })
        end
        function tick(dt) ai.update(dt) end
    "#;
    let a = game("marken", &[("scenes/s.toml", &scene), ("scripts/s.luau", s)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 600);
    assert_eq!(g.eval("return most").unwrap(), "2");
    let n = |g: &mut Game, code: &str| g.eval(&format!("return {code}")).unwrap().parse::<f32>().unwrap();
    assert!(n(&mut g, "blows") >= 6.0 && n(&mut g, "close") >= 0.59, "{}", n(&mut g, "close"));
}

#[test]
fn mistakes_in_minds_name_the_file() {
    let bad = |text: &str| {
        let scene = "[[entity]]\nname = \"bo\"\nparts.mind = { is = \"bad\" }\n";
        let a = game("minds_bad", &[("scenes/s.toml", scene), ("scripts/s.luau", ""), ("minds/bad.toml", text)]);
        Game::new(&a, "s", Default::default()).err().map(|e| format!("{e:#}")).unwrap_or_default()
    };
    for (text, words) in [
        ("like = \"gard\"", ["minds/bad.toml", "nothing called 'gard'"]),
        ("like = \"bad\"", ["minds/bad.toml", "nothing called 'bad'"]),
        ("like = \"civilian\"\nsped = 2", ["minds/bad.toml", "sped"]),
        ("like = \"guard\"", ["bo", "needs attacks"]),
        ("like = \"guard\"\nattacks = [{ clip = \"a\", damage = 2 }]", ["minds/bad.toml", "reach"]),
        ("[[do]]\nwhat = \"danse\"", ["do[1]", "no block 'danse'"]),
        ("[[do]]\nwhat = \"roam\"\nwhen = [\"angry\"]", ["do[1] (roam)", "no mood 'angry'"]),
        ("[[do]]\nwhat = \"use\"", ["do[1] (use)", "spot"]),
    ] {
        let e = bad(text);
        assert!(words.iter().all(|w| e.contains(w)), "{text}: {e}");
    }
}

/// Ein Gegner, der mitten im Ablauf verschwindet, bricht das Spiel nicht ab. Ein Fehler im Skript tut es weiterhin
#[test]
fn a_foe_may_vanish_at_any_moment() {
    let s = r#"
        ai = require("skald/ai")
        world:spawn({ name = "hero", pos = v3(3, 0, 0) })
        near, runs = nil, 0
        ai.mind(world:spawn({ name = "guard" }), { team = "fort", options = { {
            name = "stare",
            want = function(me) return if me.foe then 0.9 else 0 end,
            run = function(me)
                local foe = me.foe.who
                runs += 1
                while true do
                    -- Auch in einer Bedingung kann das passieren
                    if asks then wait_for(function() return foe.pos.x > 99 end) end
                    near = foe.pos.x + if broken then nothing.at.all else 0
                    wait(0)
                end
            end,
        } } })
        function tick(dt) ai.update(dt) end
        function tell() world:find("guard"):tell(world:find("hero"), nil, 1) end
    "#;
    let a = game("vanish", &[("scenes/s.toml", ""), ("scripts/s.luau", s)]);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 2);
    g.eval("tell()").unwrap();
    run(&mut g, &a, 40);
    assert_eq!(g.eval("return runs .. ' ' .. near").unwrap(), "1 3");
    g.eval("world:find('hero'):remove()").unwrap();
    run(&mut g, &a, 60);
    let now = "local me = ai.of(world:find('guard')) return me.foe == nil and #me.path == 0";
    assert_eq!(g.eval(now).unwrap(), "true");
    run(&mut g, &a, 400);
    g.eval("world:spawn({ name = 'hero', pos = v3(3, 0, 0) }) tell()").unwrap();
    run(&mut g, &a, 40);
    assert_eq!(g.eval("return runs").unwrap(), "2");
    g.eval("asks = true").unwrap();
    run(&mut g, &a, 3);
    g.eval("world:find('hero'):remove()").unwrap();
    run(&mut g, &a, 460);
    g.eval("world:spawn({ name = 'hero', pos = v3(3, 0, 0) }) tell() asks = false").unwrap();
    run(&mut g, &a, 40);
    assert_eq!(g.eval("return runs").unwrap(), "3");
    g.eval("broken = true").unwrap();
    assert!(g.tick(&a, hilfe::frame(), [1920, 1080]).is_err(), "a mistake of the script is still told");
}
