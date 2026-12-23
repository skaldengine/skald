//! Bosse aus Textdateien: Folgen, Phasen, Antworten, Ansagen. Ohne Wegenetz, also stehen sich beide gegenüber.
#[allow(dead_code)]
mod hilfe;
#[allow(dead_code)]
#[path = "laufen/hilfe.rs"]
mod leib;

use hilfe::{game, run};
use skald_asset::MeshInfo;
use skald_core::{assets::Assets, script::Game};
use std::sync::Arc;

const BOSS: &str = r#"like = "boss"
hp = 100
poise = 1000
drop = ["circle", "close in"]
[senses]
close = 5
memory = 60
[tell]
least = 0.4
[[attacks]]
name = "hit"
clip = "hieb"
bone = "hand_r"
damage = 1
reach = [0.2, 3]
[[attacks]]
name = "big"
clip = "hieb"
bone = "hand_r"
damage = 1
reach = [0.2, 3]
tell = 0.45
[[pattern]]
name = "double"
moves = ["hit", 0.2, "hit"]
pause = [0.2, 0.3]
[[pattern]]
name = "rush"
moves = ["big"]
want = 0
[[phase]]
name = "calm"
[[phase]]
name = "fury"
below = 0.5
clip = "ruf"
sends = "roar"
power = 2
[[react]]
to = "heal"
with = "rush"
"#;
const SCENE: &str = r#"
[[entity]]
pos = [0, -0.5, 0]
collider = { shape = "box", size = [20, 0.5, 20] }
[[entity]]
name = "hero"
character = "mensch"
pos = [0, 0, -2]
[[entity]]
name = "boss"
character = "mensch"
parts.mind = { is = "boss", team = "temple" }
"#;
/// Der Gegner tut nichts. Gezählt wird, was der Boss ansagt und wie lange es bis zum Schaden dauert
const SCRIPT: &str = r#"
ai = require("skald/ai")
combat = require("skald/combat")
hero = combat.fighter(world:find("hero"), { hp = 100, team = "player" })
n = { hit = 0, big = 0, roar = 0, phase = 0 }
least, most = 9, 0
function boss() return ai.of(world:find("boss")) end
on("ai:tell", function(ev)
    n[ev.attack] += 1
    begun, where = time.now, ai.who("boss").at
end)
on("clip:an", function(ev)
    if ev.f ~= boss().f or not begun then return end
    least, most, begun = math.min(least, time.now - begun), math.max(most, time.now - begun), nil
end)
on("roar", function() n.roar += 1 end)
on("ai:phase", function(ev)
    n.phase += 1
    phase = `{ev.was} {ev.phase} {ev.number}`
    go(function()
        wait(0.2)
        combat.damage(boss().f, hero, { damage = 5 }, v3(), v3())
        guarded = boss().f.hp
    end)
end)
"#;
const CLIPS: &str = r#"
[steht]
loop = true
key = [{ t = 0, hips = [0, -0.02, 0] }, { t = 2 }]
[hieb]
key = [{ t = 0, hips = [0, -0.02, 0] }, { t = 0.8 }]
event = [{ t = 0.2, name = "an" }, { t = 0.4, name = "aus" }, { t = 0.5, name = "frei" }]
[ruf]
key = [{ t = 0, hips = [0, -0.02, 0] }, { t = 0.8 }]
"#;

fn temple(name: &str) -> Assets {
    let who = "model = \"mensch\"\nanims = \"a\"\nidle = \"steht\"\nradius = 0.3\nheight = 1.8\n";
    let files = [
        ("scenes/s.toml", SCENE),
        ("scripts/s.luau", SCRIPT),
        ("minds/boss.toml", BOSS),
        ("characters/mensch.toml", who),
        ("anims/a.toml", CLIPS),
    ];
    let mut a = game(name, &files);
    let mut m = MeshInfo::default();
    m.bones = leib::bones();
    a.models.insert("mensch".into(), Arc::new(m));
    a
}
fn text(g: &mut Game, code: &str) -> String {
    g.eval(&format!("return {code}")).unwrap()
}
fn number(g: &mut Game, code: &str) -> f32 {
    let r = text(g, code);
    r.parse().unwrap_or_else(|_| panic!("{code}: {r}"))
}
fn fight(a: &Assets) -> Game {
    let mut g = Game::new(a, "s", Default::default()).unwrap();
    run(&mut g, a, 5);
    g.eval("world:find('boss'):tell(world:find('hero'), nil, 1)").unwrap();
    run(&mut g, a, 240);
    g
}

#[test]
fn blows_can_be_read_and_phases_follow_health() {
    let a = temple("boss");
    let g = &mut fight(&a);
    assert!(number(g, "n.hit") >= 2.0, "{}", text(g, "ai.who('boss').doing .. ': ' .. ai.who('boss').why"));
    // Die Marke käme nach 0,2 s. So lange braucht niemand, um einen Hieb zu erkennen
    let (least, most) = (number(g, "least"), number(g, "most"));
    assert!(least > 0.36 && most < 0.5, "{least} {most}");
    assert_eq!(text(g, "where"), "minds/boss.toml:23");
    assert_eq!(text(g, "n.big .. n.phase .. ai.who('boss').boss.phase"), "00calm");

    g.eval("boss().f.hp = 40").unwrap();
    run(g, &a, 240);
    assert_eq!(text(g, "phase"), "calm fury 2");
    assert_eq!(text(g, "n.phase .. n.roar .. boss().f.power"), "112");
    assert_eq!(text(g, "guarded"), "40", "nothing hurts it while the phase begins");

    // Nach dem Laden ist es dieselbe Phase, und sie beginnt nicht noch einmal
    g.eval("emit('saving', {})").unwrap();
    let store = g.world.borrow_mut().kept(true);
    let g = &mut Game::new(&a, "s", store).unwrap();
    run(g, &a, 120);
    assert_eq!(text(g, "n.phase .. ai.who('boss').boss.phase .. boss().f.power .. boss().f.hp"), "0fury240");
}

#[test]
fn it_answers_a_player_who_heals() {
    let a = temple("boss_heilt");
    let g = &mut fight(&a);
    g.eval("hero.hp = 50").unwrap();
    run(g, &a, 60);
    assert_eq!(text(g, "n.big"), "0", "a pattern without want is only an answer");
    g.eval("hero.hp = 90").unwrap();
    run(g, &a, 180);
    assert_eq!(text(g, "n.big"), "1");
}

/// Auch in einer schnellen Phase und wenn langsamer Ausholen allein nicht genügt
#[test]
fn a_fast_boss_can_still_be_read() {
    let quick = BOSS.replace("least = 0.4", "least = 0.8").replace("name = \"calm\"", "name = \"calm\"\nspeed = 1.5");
    let a = temple("boss_flink");
    std::fs::write(a.game.join("minds/boss.toml"), quick).unwrap();
    let g = &mut fight(&a);
    run(g, &a, 120);
    assert!(number(g, "n.hit") >= 2.0);
    let (least, most) = (number(g, "least"), number(g, "most"));
    assert!(least > 0.76 && most < 0.92, "{least} {most}");
}

#[test]
fn mistakes_name_the_line() {
    let bad = |text: &str| {
        let scene = "[[entity]]\nname = \"bo\"\nparts.mind = { is = \"bad\" }\n";
        let a = game("boss_bad", &[("scenes/s.toml", scene), ("scripts/s.luau", ""), ("minds/bad.toml", text)]);
        Game::new(&a, "s", Default::default()).err().map(|e| format!("{e:#}")).unwrap_or_default()
    };
    let top = "like = \"boss\"\nattacks = [{ clip = \"a\", damage = 2, reach = [1, 2] }]\n";
    assert_eq!(bad(top), "");
    for (more, words) in [
        ("[[pattern]]\nname = \"x\"\nmoves = [\"b\"]", ["bad.toml:3: pattern[1] (x).moves[1]", "no attack 'b'"]),
        ("[[pattern]]\nname = \"x\"\nmoves = [0.5]", ["bad.toml:3", "at least one attack"]),
        ("[[pattern]]\nname = \"x\"\nmoves = [\"a\"]\nbeyond = 4", ["bad.toml:3", "near has to be more"]),
        ("[[phase]]\n[[phase]]\nname = \"end\"", ["bad.toml:4: phase[2] (end)", "'below'"]),
        ("[[phase]]\npatterns = [\"z\"]", ["bad.toml:3", "there is no 'z'"]),
        ("[[react]]\nto = \"heal\"\nwith = \"z\"", ["bad.toml:3", "no pattern 'z'"]),
        ("[tell]\nleast = \"long\"", ["bad.toml.tell.least", "number"]),
    ] {
        let e = bad(&format!("{top}{more}"));
        assert!(words.iter().all(|w| e.contains(w)), "{more}: {e}");
    }
    let bare = bad("like = \"boss\"");
    assert!(bare.contains("needs attacks"), "{bare}");
}
