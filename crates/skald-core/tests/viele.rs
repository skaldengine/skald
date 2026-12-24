//! Zweihundert Köpfe in einer Schlacht: weit weg von jeder Kamera denken sie seltener, und nie suchen zu viele zugleich
//! einen Platz. Was ein Bild kostet, steht mit `--nocapture` dabei, geprüft wird nur, was auf jedem Rechner gleich ist.
#[allow(dead_code)]
mod hilfe;
#[allow(dead_code)]
#[path = "laufen/hilfe.rs"]
mod leib;

use hilfe::{game, run};
use skald_asset::MeshInfo;
use skald_core::{assets::Assets, script::Game};
use std::{sync::Arc, time::Instant};

/// Eine Ebene weit weg vom Ursprung, wo die Kamera steht
const SCENE: &str = r#"
[nav]
area = [240, -60, 360, 60]
[[entity]]
pos = [300, -0.5, 0]
collider = { shape = "box", size = [64, 0.5, 64] }
"#;
/// Vierzig Trupps zu fünft, je drei mit Klinge und zwei mit Bogen, zwanzig gegen zwanzig. Niemand fällt
const SCRIPT: &str = r#"
ai = require("skald/ai")
thinking = true
local BLOW = { { clip = "hieb", bone = "hand_r", damage = 0, poise = 0, stop = 0, shake = 0, reach = { 0.2, 2.2 } } }
local BOW = { damage = 0, poise = 0, stop = 0, shake = 0, range = { 5, 40 } }
local function one(team, squad, k, x, z)
    local e = world:spawn({ character = "mensch", pos = v3(x + k * 1.2, 0, z) })
    local o = { team = team, squad = squad, hp = 100, tactics = { advance = 9, together = true } }
    if k <= 3 then
        o.attacks = BLOW
        ai.melee(e, o)
    else
        o.bow = BOW
        ai.archer(e, o)
    end
end
function start()
    for s = 0, 19 do
        for k = 1, 5 do
            local x, z = 246 + s % 10 * 11, 12 + s // 10 * 8
            one("a", "a" .. s, k, x, z)
            one("b", "b" .. s, k, x, -z)
        end
    end
end
decisions, searches, rounds, slowed = 0, 0, 0, 0
function measure()
    local l = ai.load()
    rounds += 1
    decisions += l.decisions
    searches += l.searches
    slowed = l.slowed_down
end
function tick(dt)
    if thinking then ai.update(dt) end
end
"#;
const CLIPS: &str = r#"
[steht]
loop = true
key = [{ t = 0, hips = [0, -0.02, 0] }, { t = 2 }]
[hieb]
key = [{ t = 0, hips = [0, -0.02, 0] }, { t = 0.8 }]
event = [{ t = 0.2, name = "an" }, { t = 0.4, name = "aus" }, { t = 0.5, name = "frei" }]
"#;

fn number(g: &mut Game, code: &str) -> f32 {
    let r = g.eval(&format!("return {code}")).unwrap();
    r.parse().unwrap_or_else(|_| panic!("{code}: {r}"))
}
/// Acht Sekunden Schlacht. Rückgabe: Entscheidungen und Suchen je Sekunde, und wie viele langsamer dachten
fn battle(name: &str, before: &str) -> [f32; 3] {
    let who = "model = \"mensch\"\nanims = \"a\"\nidle = \"steht\"\nradius = 0.3\nheight = 1.8\n";
    let files = [
        ("scenes/s.toml", SCENE),
        ("scripts/s.luau", SCRIPT),
        ("characters/mensch.toml", who),
        ("anims/a.toml", CLIPS),
    ];
    let mut a: Assets = game(name, &files);
    let mut m = MeshInfo::default();
    m.bones = leib::bones();
    a.models.insert("mensch".into(), Arc::new(m));
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    let g = &mut g;
    g.eval(before).unwrap();
    run(g, &a, 120);
    assert_eq!(number(g, "#ai.list"), 200.0);
    let t = Instant::now();
    for _ in 0..8 {
        run(g, &a, 60);
        g.eval("measure()").unwrap();
    }
    let with = t.elapsed().as_secs_f32() * 1000.0 / 480.0;
    let out = ["decisions / rounds", "searches / rounds", "slowed"].map(|n| number(g, n));
    // Dasselbe Bild ohne Köpfe. Wer unterwegs war, geht weiter
    g.eval("thinking = false").unwrap();
    let t = Instant::now();
    run(g, &a, 60);
    let without = t.elapsed().as_secs_f32() * 1000.0 / 60.0;
    println!("{name}: {with:.2} ms a frame, {without:.2} ms without minds, {out:?}");
    out
}

#[test]
fn two_hundred_think_less_often_when_nobody_is_near() {
    let [near, places, slowed] = battle("viele_nah", "cam.pos = v3(300, 6, 0) cam.target = v3(300, 0, -10)");
    assert!(near > 400.0, "the camera is among them, {near} decisions a second");
    assert!(places <= 4.0 * 61.0, "{places} searches a second");
    let [far, places, all] = battle("viele_fern", "");
    assert!(far < near * 0.6 && far > 100.0, "{far} decisions a second far away, {near} close by");
    assert!(places <= 4.0 * 61.0, "{places} searches a second");
    assert!(all > 190.0 && slowed < all, "{slowed} and {all} think less often");
}
