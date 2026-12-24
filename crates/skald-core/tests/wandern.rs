//! Ein Netz der Wege, das mitwandert (`[nav] around`): Es reicht nie bis ans Ziel, und doch kommt jeder an.
#[allow(dead_code)]
mod hilfe;
#[allow(dead_code)]
#[path = "laufen/hilfe.rs"]
mod leib;

use hilfe::{game, run};
use skald_asset::MeshInfo;
use skald_core::{assets::Assets, script::Game};
use std::sync::Arc;

/// Ein halber Kilometer ebener Boden. Die Kamera bleibt an seinem Anfang
const SCENE: &str = r#"
[nav]
around = 40
[camera]
pos = [0, 3, 8]
target = [0, 0, 0]
[[entity]]
pos = [0, -0.5, -250]
collider = { shape = "box", size = [40, 0.5, 300] }
[[entity]]
name = "walker"
character = "mensch"
"#;
const SCRIPT: &str = r#"
walker = world:find("walker")
blocked = 0
on("blocked", function() blocked += 1 end)
"#;

fn world(name: &str, more: &str) -> (Assets, Game) {
    let who = "model = \"mensch\"\nanims = \"a\"\nidle = \"steht\"\nradius = 0.3\nheight = 1.8\n";
    let clips = "[steht]\nloop = true\nkey = [{ t = 0, hips = [0, -0.02, 0] }, { t = 2 }]\n";
    let scene = format!("{SCENE}{more}");
    let files = [
        ("scenes/s.toml", &scene[..]),
        ("scripts/s.luau", SCRIPT),
        ("characters/mensch.toml", who),
        ("anims/a.toml", clips),
    ];
    let mut a = game(name, &files);
    let mut m = MeshInfo::default();
    m.bones = leib::bones();
    a.models.insert("mensch".into(), Arc::new(m));
    let g = Game::new(&a, "s", Default::default()).unwrap();
    (a, g)
}
fn text(g: &mut Game, code: &str) -> String {
    g.eval(&format!("return {code}")).unwrap()
}
fn tiles(g: &Game) -> usize {
    g.world.borrow().ai.nav.as_ref().unwrap().nets[0].mesh.count()
}

#[test]
fn somebody_reaches_a_place_far_outside_the_mesh() {
    let (a, mut g) = world("wandern_weit", "");
    let g = &mut g;
    // Um die Kamera ist es vom ersten Bild an da, weit weg nicht
    assert_eq!(text(g, "nav:spot(v3(0, 0, -20)) ~= nil, nav:spot(v3(0, 0, -200)) == nil"), "true true");
    g.eval("walker:go_to(v3(4, 0, -260), { speed = 6 })").unwrap();
    let mut most = 0;
    for _ in 0..70 {
        run(g, &a, 40);
        most = most.max(tiles(g));
    }
    let far = text(g, "dist(walker.pos, v3(4, 0, -260)) < 0.6, walker.going, blocked");
    assert_eq!(far, "true there 0", "it stands at {}", text(g, "walker.pos"));
    // Zwei Kreise mit etwas Spielraum, und unterwegs bleibt nichts liegen
    assert!(most < 170, "{most} tiles");
    assert_eq!(text(g, "nav:spot(v3(0, 0, -130)) == nil, nav:spot(v3(0, 0, -20)) ~= nil"), "true true");
}
#[test]
fn after_a_cut_the_mesh_is_there_at_once() {
    let (a, mut g) = world("wandern_schnitt", "");
    let g = &mut g;
    run(g, &a, 20);
    g.eval("cam.pos = v3(0, 3, -400) cam.target = v3(0, 0, -410) cam:cut()").unwrap();
    run(g, &a, 1);
    assert_eq!(text(g, "nav:spot(v3(0, 0, -420)) ~= nil"), "true");
}
#[test]
fn a_wall_that_comes_while_nobody_is_there_is_known_later() {
    let wall = "[[entity]]\nname = \"wall\"\npos = [0, 1, -160]\ncollider = { shape = \"box\", size = [12, 1, 0.5] }\n";
    let (a, mut g) = world("wandern_wand", wall);
    let g = &mut g;
    g.eval("world:find('wall').pos = v3(0, 1, -120)").unwrap();
    run(g, &a, 30);
    g.eval("walker:go_to(v3(0, 0, -150), { speed = 6 })").unwrap();
    run(g, &a, 2400);
    // Der Weg führt um ihr Ende, 12 m neben der geraden Linie
    assert_eq!(text(g, "dist(walker.pos, v3(0, 0, -150)) < 0.6, blocked"), "true 0");
}
#[test]
fn area_and_around_do_not_go_together() {
    let bad = "[nav]\naround = 40\narea = [0, 0, 9, 9]\n";
    let a = game("wandern_beides", &[("scenes/s.toml", bad), ("scripts/s.luau", "")]);
    let e = format!("{:#}", Game::new(&a, "s", Default::default()).err().unwrap());
    assert!(e.contains("around one that travels"), "{e}");
}
