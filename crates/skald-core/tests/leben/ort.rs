//! Ein kleiner Ort: ein Feld, ein Haus, ein Held und die Angaben derer, die dort leben.
use crate::{
    hilfe::{game, run},
    leib,
};
use skald_asset::MeshInfo;
use skald_core::{assets::Assets, script::Game};
use std::sync::Arc;

const FOLK: &str = r#"like = "villager"
team = "village"
friends = ["player"]
law = 60
social = 0
spread = 0
plan = [[6, "work"], [20, "sleep", "home"]]
[ties]
bo = 1
[lines]
greet = ["Hello."]
greet_theft = ["Thief."]
"#;
/// Läuft zu jemandem, der kämpfen kann
const TELLER: &str = "like = \"folk\"\nreports = true\n";
/// Lebt auch weiter, wenn niemand zusieht
const FAR: &str = "like = \"folk\"\nfar = 60\n";
const GUARD: &str = r#"like = "guard"
team = "village"
friends = ["player"]
law = 30
[[attacks]]
clip = "steht"
damage = 1
reach = [0.2, 2]
"#;
const PEOPLE: &str = "[deed.theft]\nworth = -0.5\nfine = 70\n[deed.song]\nworth = 0.4\nspreads = 0\n";
pub const SCENE: &str = r#"
[nav]
hour = 10
[[nav.spot]]
name = "field"
kind = "work"
pos = [-12, 0, 0]
places = 4
ring = 1
[[nav.spot]]
name = "home"
kind = "sleep"
pos = [12, 0, 10]
places = 2
inside = true
[[entity]]
pos = [0, -0.5, 0]
collider = { shape = "box", size = [20, 0.5, 20] }
[[entity]]
name = "hero"
character = "mensch"
pos = [0, 0, -4]
"#;
const SCRIPT: &str = r#"
ai = require("skald/ai")
hero = world:find("hero")
hero.team = "player"
said, crimes, reports, places = {}, 0, 0, {}
on("ai:greet", function(ev) table.insert(said, ev.line) end)
on("ai:crime", function() crimes += 1 end)
on("ai:report", function() reports += 1 end)
on("ai:spot", function(ev) if ev.on then table.insert(places, ev.spot.name) end end)
function put(name, mind, at, yaw, more)
    local e = world:spawn({ name = name, character = "mensch", pos = at, rot = { yaw or 0, 0, 0 } })
    return ai.make(e, mind, more)
end
function of(name) return ai.of(world:find(name)) end
function near(name, x, z, far) return dist(flat(world:find(name).pos), v3(x, 0, z)) < (far or 1.5) end
function tick(dt) ai.update(dt) end
"#;

pub fn world(name: &str, scene: &str) -> (Assets, Game) {
    let who = "model = \"mensch\"\nanims = \"a\"\nidle = \"steht\"\nradius = 0.3\nheight = 1.8\n";
    let files = [
        ("scenes/s.toml", scene),
        ("scripts/s.luau", SCRIPT),
        ("people.toml", PEOPLE),
        ("minds/folk.toml", FOLK),
        ("minds/teller.toml", TELLER),
        ("minds/far.toml", FAR),
        ("minds/guard.toml", GUARD),
        ("characters/mensch.toml", who),
        ("anims/a.toml", "[steht]\nloop = true\nkey = [{ t = 0, hips = [0, -0.02, 0] }, { t = 2 }]\n"),
    ];
    let mut a = game(name, &files);
    let mut m = MeshInfo::default();
    m.bones = leib::bones();
    a.models.insert("mensch".into(), Arc::new(m));
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 5);
    (a, g)
}
pub fn text(g: &mut Game, code: &str) -> String {
    g.eval(&format!("return {code}")).unwrap()
}
pub fn number(g: &mut Game, code: &str) -> f32 {
    let r = text(g, code);
    r.parse().unwrap_or_else(|_| panic!("{code}: {r}"))
}
/// Höchstens drei Sekunden, bis das gilt
pub fn until(g: &mut Game, a: &Assets, what: &str) {
    for _ in 0..36 {
        if text(g, what) == "true" {
            return;
        }
        run(g, a, 5);
    }
    panic!("not after three seconds: {what}, {}", text(g, "table.concat(ai.why('ada'), ' ')"));
}
