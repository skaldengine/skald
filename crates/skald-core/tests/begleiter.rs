//! Begleiter: mitgehen, warten, sich einmischen, zu Boden gehen und wieder aufstehen, aus dem Weg gehen.
#[allow(dead_code)]
mod hilfe;
#[allow(dead_code)]
#[path = "laufen/hilfe.rs"]
mod leib;

use hilfe::{game, run};
use skald_asset::MeshInfo;
use skald_core::{assets::Assets, script::Game};
use std::sync::Arc;

const MIND: &str = r#"like = "companion"
hp = 50
begs = 0.5
[senses]
memory = 60
[down]
help = 1
share = 0.5
bleeds = 5
[[attacks]]
clip = "hieb"
bone = "hand_r"
damage = 1
reach = [0.2, 3]
"#;
const SCENE: &str = r#"
[nav]
[[entity]]
pos = [0, -0.5, 0]
collider = { shape = "box", size = [30, 0.5, 30] }
[[entity]]
name = "hero"
character = "mensch"
[[entity]]
name = "mate"
character = "mensch"
pos = [1.3, 0, 1.6]
parts.mind = { is = "mate" }
[[entity]]
name = "raider"
character = "mensch"
pos = [0, 0, -14]
"#;
/// `go`: wohin der Held läuft. Der Räuber steht nur da, bis ihm jemand sagt, wen er schlägt
const SCRIPT: &str = r#"
ai = require("skald/ai")
combat = require("skald/combat")
hero = combat.fighter(world:find("hero"), { hp = 100, team = "player" })
raider = combat.fighter(world:find("raider"), { hp = 1000, team = "raiders", poise = 1000 })
world:find("raider").team = "raiders"
n = { ["ai:down"] = 0, ["ai:up"] = 0, ["ai:order"] = 0, ["ai:healed"] = 0, death = 0 }
for name in n do
    on(name, function() n[name] += 1 end)
end
went = v3()
did = {}
function tick(dt)
    hero.e.vel = went
    local me = mate()
    if me then did[me:doing()] = true end
end
function mate() return ai.of(world:find("mate")) end
function far(name) return dist(world:find(name).pos, mate().e.pos) end
function hit(whom, by, amount) combat.damage(whom, by, { damage = amount }, v3(), v3()) end
"#;
const CLIPS: &str = r#"
[steht]
loop = true
key = [{ t = 0, hips = [0, -0.02, 0] }, { t = 2 }]
[hieb]
key = [{ t = 0, hips = [0, -0.02, 0] }, { t = 0.8 }]
event = [{ t = 0.2, name = "an" }, { t = 0.4, name = "aus" }, { t = 0.5, name = "frei" }]
"#;

fn road(name: &str) -> (Assets, Game) {
    let who = "model = \"mensch\"\nanims = \"a\"\nidle = \"steht\"\nradius = 0.3\nheight = 1.8\n";
    let files = [
        ("scenes/s.toml", SCENE),
        ("scripts/s.luau", SCRIPT),
        ("minds/mate.toml", MIND),
        ("characters/mensch.toml", who),
        ("anims/a.toml", CLIPS),
    ];
    let mut a = game(name, &files);
    let mut m = MeshInfo::default();
    m.bones = leib::bones();
    a.models.insert("mensch".into(), Arc::new(m));
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 20);
    (a, g)
}
fn text(g: &mut Game, code: &str) -> String {
    g.eval(&format!("return {code}")).unwrap()
}
fn number(g: &mut Game, code: &str) -> f32 {
    let r = text(g, code);
    r.parse().unwrap_or_else(|_| panic!("{code}: {r}"))
}

#[test]
fn a_turn_that_is_no_number_is_said_and_not_walked() {
    let (a, mut g) = road("begleiter_drehung");
    for o in ["turn = 0 / 0", "turn = -90", "yaw = 0 / 0"] {
        let r = g.eval(&format!("world:find('raider'):go_to(v3(4, 0, -9), {{ {o} }})"));
        assert!(r.is_err(), "{o}");
    }
    g.eval("world:find('raider'):go_to(v3(4, 0, -9), { turn = 0 })").unwrap();
    run(&mut g, &a, 30);
}
#[test]
fn it_comes_along_waits_and_comes_again() {
    let (a, mut g) = road("begleiter");
    let g = &mut g;
    assert_eq!(text(g, "mate():doing() .. ' ' .. mate().lead.name"), "follow hero");
    g.eval("went = v3(0, 0, 3)").unwrap();
    run(g, &a, 240);
    let far = number(g, "far('hero')");
    assert!(number(g, "hero.e.pos.z") > 10.0 && far < 6.0, "it is {far} m behind");
    g.eval("went = v3()").unwrap();
    run(g, &a, 120);
    assert!(number(g, "vector.magnitude(mate().e.vel)") < 0.1);

    assert_eq!(text(g, "ai.order('mate', 'wait')"), "1");
    g.eval("went = v3(0, 0, 3)").unwrap();
    run(g, &a, 180);
    g.eval("went = v3()").unwrap();
    assert!(number(g, "far('hero')") > 7.0);
    assert_eq!(text(g, "mate():doing()"), "wait");
    g.eval("ai.order(ai.company(hero.e), 'go', v3(5, 0, 5))").unwrap();
    run(g, &a, 420);
    assert!(number(g, "dist(mate().e.pos, v3(5, 0, 5))") < 0.8);

    // Was er tun soll, steht im Spielstand
    g.eval("ai.order('mate', 'passive') emit('saving', {})").unwrap();
    let store = g.world.borrow_mut().kept(true);
    let g = &mut Game::new(&a, "s", store).unwrap();
    run(g, &a, 20);
    assert_eq!(text(g, "mate().data.order .. mate().data.stance .. mate():doing()"), "waitpassivewait");
    g.eval("ai.order('mate', 'follow')").unwrap();
    run(g, &a, 400);
    assert!(number(g, "far('hero')") < 4.0);
}

#[test]
fn whom_it_fights_is_up_to_the_player() {
    let (a, mut g) = road("begleiter_kampf");
    let g = &mut g;
    let foe = "tostring(mate().foe and mate().foe.who.name)";
    // Zu weit weg vom Anführer: Er weiß davon und bleibt trotzdem
    g.eval("mate().e:tell(raider.e, nil, 1)").unwrap();
    run(g, &a, 30);
    assert_eq!(text(g, foe), "nil");
    g.eval("raider.e:teleport(v3(0, 0, -6)) ai.order('mate', 'defend')").unwrap();
    run(g, &a, 60);
    assert_eq!(text(g, foe), "nil", "nobody was attacked yet");
    g.eval("hit(hero, raider, 1)").unwrap();
    run(g, &a, 30);
    assert_eq!(text(g, foe), "raider");
    g.eval("ai.order('mate', 'passive')").unwrap();
    run(g, &a, 60);
    assert_eq!(text(g, foe), "nil");
    g.eval("ai.order('mate', 'attack', raider.e)").unwrap();
    run(g, &a, 300);
    assert_eq!(text(g, foe), "raider");
    let doing = text(g, "ai.who('mate').doing .. ': ' .. ai.who('mate').why");
    assert_eq!(text(g, "did['fight > strike']"), "true", "{doing}");
    assert!(number(g, "far('raider')") < 4.0, "{doing}");
}

#[test]
fn it_goes_down_and_gets_up_again() {
    let (a, mut g) = road("begleiter_liegt");
    let g = &mut g;
    g.eval("ai.order('mate', 'wait') went = v3(0, 0, 3) hit(mate().f, raider, 20)").unwrap();
    run(g, &a, 120);
    g.eval("went = v3()").unwrap();
    assert_eq!(text(g, "ai.heal(mate().e, 5) .. ' ' .. mate().f.hp"), "5 35");
    g.eval("hit(mate().f, raider, 99)").unwrap();
    run(g, &a, 30);
    assert_eq!(text(g, "mate():doing() .. mate().f.hp .. tostring(mate().e.hurtable) .. mate().e.team"), "down1false");
    assert_eq!(text(g, "table.concat({ n['ai:down'], n.death, n['ai:up'] }, ' ')"), "1 0 0");
    // Der Held kommt zurück und bleibt bei ihm stehen
    g.eval("hero.e:teleport(mate().e.pos + v3(1, 0, 0))").unwrap();
    run(g, &a, 90);
    assert_eq!(text(g, "mate().f.hp .. tostring(mate().e.hurtable) .. n['ai:up']"), "25true1");

    // Noch einmal, und niemand kommt
    g.eval("hero.e:teleport(v3(0, 0, 20)) mate().f.invuln = 0 hit(mate().f, raider, 99)").unwrap();
    run(g, &a, 200);
    assert_eq!(text(g, "n.death .. mate():doing()"), "0down");
    run(g, &a, 200);
    assert_eq!(text(g, "n.death .. tostring(mate():dead())"), "1true");
}

#[test]
fn it_steps_out_of_the_way() {
    let (a, mut g) = road("begleiter_platz");
    let g = &mut g;
    g.eval("hero.e:teleport(v3(0, 0, -4)) mate().e:teleport(v3(0.1, 0, 0)) did = {}").unwrap();
    g.eval("ai.order('mate', 'wait') went = v3(0, 0, 2)").unwrap();
    run(g, &a, 200);
    assert_eq!(text(g, "did['step aside']"), "true");
    // Der Held kam durch und wurde nicht zur Seite geschoben, danach steht jeder wieder an seinem Platz
    assert!(number(g, "hero.e.pos.z") > 2.0 && number(g, "math.abs(hero.e.pos.x)") < 0.4);
    run(g, &a, 200);
    assert!(number(g, "dist(mate().e.pos, v3(0.1, 0, 0))") < 0.9);
}

#[test]
fn wrong_orders_are_explained() {
    let (_, mut g) = road("begleiter_falsch");
    let mut says = |code: &str| format!("{:#}", g.eval(code).unwrap_err());
    assert!(says("ai.order('mate', 'dance')").contains("follow, wait, go, attack, guard, defend, passive"));
    assert!(says("ai.order('mate', 'go')").contains("needs a place"));
    let bad = |text: &str| {
        let scene = "[[entity]]\nname = \"bo\"\nparts.mind = { is = \"bad\" }\n";
        let a = game("begleiter_text", &[("scenes/s.toml", scene), ("scripts/s.luau", ""), ("minds/bad.toml", text)]);
        Game::new(&a, "s", Default::default()).err().map(|e| format!("{e:#}")).unwrap_or_default()
    };
    assert_eq!(bad("like = \"companion\""), "", "it may come along without a weapon");
    let e = bad("like = \"companion\"\nstance = \"angry\"");
    assert!(e.contains("minds/bad.toml: stance cannot be 'angry'. There are: guard, defend, passive"), "{e}");
    let e = bad("like = \"companion\"\n[down]\nshares = 2");
    assert!(e.contains("minds/bad.toml.down") && e.contains("shares"), "{e}");
}
