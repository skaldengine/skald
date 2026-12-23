//! Köpfe nach dem Laden: Jeder weiß noch, was er wusste, und niemand merkt etwas zum zweiten Mal.
mod hilfe;

use hilfe::{game, run};
use skald_core::{assets::Assets, script::Game};

const SCENE: &str = r#"
[[entity]]
name = "hero"
[[entity]]
name = "guard"
pos = [4, 0, 0]
parts.mind = { is = "watcher" }
[[entity]]
name = "fallen"
pos = [8, 0, 0]
parts.mind = { is = "watcher" }
[[entity]]
name = "idler"
pos = [12, 0, 0]
parts.mind = { is = "watcher" }
"#;
const WATCHER: &str = r#"
team = "fort"
hp = 50
[senses]
memory = 60
[[do]]
what = "play"
sends = "ping"
when = ["combat"]
"#;
/// Zählt, was der Kopf meldet, und kann fragen, wie es ihm geht
const SCRIPT: &str = r#"
ai = require("skald/ai")
n = { spotted = 0, death = 0, ["ai:fallen"] = 0, ["ai:level"] = 0 }
for name in n do
    on(name, function() n[name] += 1 end)
end
function of(name) return ai.of(world:find(name)) end
function knows(name) return world:find(name):knows(world:find("hero")) end
"#;

/// Wie ein geschriebener und wieder geladener Spielstand
fn again(g: &mut Game, a: &Assets) -> Game {
    g.eval("emit('saving', {})").unwrap();
    let store = g.world.borrow_mut().kept(true);
    g.eval("emit('saved', {})").unwrap();
    Game::new(a, "s", store).unwrap()
}
fn number(g: &mut Game, code: &str) -> f32 {
    let r = g.eval(&format!("return {code}")).unwrap();
    r.parse().unwrap_or_else(|_| panic!("{code}: {r}"))
}
fn text(g: &mut Game, code: &str) -> String {
    g.eval(&format!("return {code}")).unwrap()
}
fn fort(name: &str) -> Assets {
    let files = [("scenes/s.toml", SCENE), ("scripts/s.luau", SCRIPT), ("minds/watcher.toml", WATCHER)];
    game(name, &files)
}

#[test]
fn minds_go_on_after_loading() {
    let a = fort("koepfe_stand");
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 5);
    g.eval("world:find('guard'):tell(world:find('hero'), v3(3, 0, 4), 1)").unwrap();
    g.eval("local m = of('guard') m.f.hp = 20 m.data.coins = 3 of('fallen').f.hp = 0").unwrap();
    run(&mut g, &a, 90);
    assert_eq!(text(&mut g, "of('guard').level"), "combat");
    assert_eq!(text(&mut g, "of('fallen').gone"), "true");
    assert_eq!(number(&mut g, "n.spotted"), 1.0);
    let (mood, since) = (number(&mut g, "of('guard'):mood()"), number(&mut g, "knows('guard').since"));
    assert!(mood > 1.0 && since > 1.0, "{mood} {since}");

    let mut new = again(&mut g, &a);
    assert_eq!(text(&mut g, "store._minds == nil"), "true", "the running game keeps nothing of it");
    let (g, a) = (&mut new, &a);
    run(g, a, 6);
    assert_eq!(text(g, "of('guard').level"), "combat");
    assert_eq!((number(g, "of('guard').f.hp"), number(g, "of('guard').data.coins")), (20.0, 3.0));
    for (code, was) in [("of('guard'):mood()", mood), ("knows('guard').since", since)] {
        let now = number(g, code);
        assert!((was..was + 0.3).contains(&now), "{code}: {was} became {now}");
    }
    assert_eq!(text(g, "knows('guard').pos.z"), "4");
    // Noch einmal gespeichert, bevor jemand nachgesehen hat: Nichts geht verloren
    let mut soon = again(g, a);
    let mut late = again(&mut soon, a);
    for g in [&mut soon, &mut late] {
        run(g, a, 6);
        assert_eq!(text(g, "of('guard').level .. of('guard').data.coins"), "combat3");
    }
    // Der Tote liegt schon da, der dritte weiß von nichts
    assert_eq!(text(g, "of('fallen').gone and of('fallen'):dead() and of('fallen').f.state"), "tot");
    assert_eq!(text(g, "of('idler').level == 'calm' and knows('idler') == nil and of('idler').f.hp"), "50");
    run(g, a, 30);
    let told = "table.concat({ n.spotted, n.death, n['ai:fallen'], n['ai:level'] }, ' ')";
    assert_eq!(text(g, told), "0 0 1 1", "spotted, death, ai:fallen, ai:level");
    assert_eq!(text(g, "store._minds == nil"), "true");
}

/// Köpfe gehören zum Augenblick. Wer eine Szene neu betritt, trifft sie ahnungslos an
#[test]
fn a_new_game_starts_without_memories() {
    let a = fort("koepfe_neu");
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 5);
    g.eval("world:find('guard'):tell(world:find('hero'), nil, 1)").unwrap();
    run(&mut g, &a, 60);
    g.eval("emit('saving', {})").unwrap();
    // Nur der Inhalt, nicht der Augenblick: So beginnt die Szene von vorn
    let store = g.world.borrow_mut().kept(false);
    let mut g = Game::new(&a, "s", store).unwrap();
    run(&mut g, &a, 30);
    assert_eq!(text(&mut g, "of('guard').level == 'calm' and knows('guard') == nil"), "true");
}

/// Wer mit seiner Zone geht und wiederkommt, ist derselbe: verletzt, wenn er es war, und tot, wenn er tot war
#[test]
fn minds_come_back_with_their_zone() {
    let world = r#"
[camera]
pos = [0, 2, 0]
[[zone]]
scene = "yard"
pos = [0, 0, -40]
size = [20, 20]
near = 60
[[entity]]
name = "hero"
"#;
    // Alles außer dem Helden steht in der Zone
    let yard = &SCENE[SCENE.rfind("[[entity]]\nname = \"guard\"").unwrap()..];
    let files = [
        ("scenes/s.toml", world),
        ("scenes/yard.toml", yard),
        ("scripts/s.luau", SCRIPT),
        ("minds/watcher.toml", WATCHER),
    ];
    let a = game("koepfe_zone", &files);
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 5);
    g.eval("of('guard').f.hp = 20 of('guard').data.coins = 3 of('fallen').f.hp = 0").unwrap();
    run(&mut g, &a, 60);
    // Ein Sprung der Kamera: Die Zone geht und kommt sofort
    g.eval("cam.pos = v3(400, 2, 0)").unwrap();
    run(&mut g, &a, 30);
    assert_eq!(text(&mut g, "world:find('guard') == nil and #ai.list == 0"), "true");
    // Auch ein Spielstand aus der Ferne vergisst sie nicht
    let mut far = again(&mut g, &a);
    for g in [&mut g, &mut far] {
        g.eval("cam.pos = v3(0, 2, 0)").unwrap();
        run(g, &a, 30);
        assert_eq!(
            text(g, "of('guard').f.hp .. ' ' .. of('guard').data.coins .. ' ' .. of('guard').level"),
            "20 3 calm"
        );
        assert_eq!(text(g, "of('fallen').gone and of('fallen'):dead()"), "true");
        assert_eq!(text(g, "of('idler').f.hp"), "50");
    }
}
