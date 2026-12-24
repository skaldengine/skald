//! Der Editor führt die Welt einem geänderten Text nach. Heraus kommt dasselbe wie bei einem Neuaufbau.
mod hilfe;

use hilfe::game;
use skald_core::{
    assets::Assets,
    scene::SceneDesc,
    script::Game,
    world::{Follow, World},
};

const SCENE: &str = "
[[entity]]
name = \"a\"
model = \"wurm\"
collider = { shape = \"sphere\", size = [0.5] }
[[entity]]
name = \"b\"
model = \"wurm\"
pos = [1, 0, 0]
[[place]]
model = \"wurm\"
rows = \"\"\"
1 2 3
4 5 6
7 8 9
\"\"\"
[[scatter]]
models = [\"wurm\"]
count = 20
[[light]]
pos = [0, 2, 0]
";
/// Alles, was man sieht, ohne Nummern und Reihenfolge
fn seen(w: &World) -> Vec<String> {
    let mut v: Vec<String> = (w.entities.iter())
        .map(|e| {
            let from = w.whence(e);
            let solid = e.body.as_ref().map(|b| (b.on, b.desc.shape.clone(), b.at.0));
            let at = format!("{:?} {:?} {:?}", e.pos, e.rot, e.scale);
            format!("{} {} {at} {} {:?} {solid:?} {from:?}", e.name, e.model, e.glow, e.parts)
        })
        .collect();
    // Bewuchs, der nichts aufhält, ist kein Ding, sondern ein Feld
    v.extend(
        w.fields.iter().flat_map(|f| f.seeds.iter().map(|s| format!("{:?} {:?} {}", f.looks.models, s.pos, s.scale))),
    );
    v.push(format!("{:?} {:?}", w.scene.light, w.phys.count()));
    v.sort();
    v
}
fn publish(a: &Assets, text: &str) {
    a.unsaved.replace([("scenes/s.toml".into(), text.into())].into());
}

#[test]
fn a_followed_world_is_a_new_world() {
    let a = game("folgen", &[("scenes/s.toml", SCENE), ("scripts/s.luau", "")]);
    let mut w = Game::world(&a, "s").unwrap();
    let mut f = Follow::adopt(&w);
    let texts = [
        SCENE.replace("pos = [1, 0, 0]", "pos = [3, 0, 0]\nglow = 2"),
        SCENE.replace("pos = [1, 0, 0]", "pos = [1, 0, 0]\nparts.door = { move = [0, 3, 0] }"),
        SCENE.replace("4 5 6\n", ""),
        SCENE.replace("4 5 6\n", "4 5 6 90\n1 1 1\n2 2 2\n"),
        SCENE.replace("name = \"a\"\n", "name = \"c\"\nscale = 3\n"),
        SCENE.replace("[[place]]", "[[entity]]\nmodel = \"wurm\"\n[[place]]\nglow = 1"),
        SCENE.replace("count = 20", "count = 5"),
        SCENE.replace("count = 20", "count = 5\n[[scatter]]\nmodels = [\"wurm\"]\ncount = 7"),
        SCENE.replace("count = 20", "count = 5\ncollide = 0.2"),
        SCENE.split("[[place]]").next().unwrap().into(),
        "[[light]]\n".into(),
        SCENE.into(),
    ];
    for t in &texts {
        publish(&a, t);
        w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap();
        let new = Game::world(&a, "s").unwrap();
        assert_eq!(seen(&w), seen(&new), "after\n{t}");
    }
}
#[test]
fn what_stays_is_not_made_again() {
    let a = game("folgen_wenig", &[("scenes/s.toml", SCENE), ("scripts/s.luau", "")]);
    let mut w = Game::world(&a, "s").unwrap();
    let mut f = Follow::adopt(&w);
    let ids: Vec<u32> = w.entities.iter().map(|e| e.id).collect();
    publish(&a, &SCENE.replace("pos = [1, 0, 0]", "pos = [3, 0, 0]").replace("7 8 9", "7 7 7"));
    let d = w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap();
    assert_eq!((d.made, d.gone, d.kept), (0, 0, 2));
    assert_eq!(w.entities.iter().map(|e| e.id).collect::<Vec<_>>(), ids);
}
#[test]
fn a_mistake_costs_only_itself() {
    let a = game("folgen_fehler", &[("scenes/s.toml", SCENE), ("scripts/s.luau", "")]);
    let mut w = Game::world(&a, "s").unwrap();
    let (mut f, n) = (Follow::adopt(&w), w.entities.len());
    publish(&a, &SCENE.replacen("model = \"wurm\"", "model = \"nichts\"", 1));
    let e = w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap_err();
    assert!(format!("{e:#}").contains("nichts"), "{e:#}");
    assert_eq!(w.entities.len(), n - 1);
    // Was an Ort und Stelle geändert wird, wird so geprüft, als entstünde es
    publish(&a, &SCENE.replace("pos = [1, 0, 0]", "light = { range = 0 }"));
    let e = w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap_err();
    assert!(format!("{e:#}").contains("range"), "{e:#}");
    publish(&a, SCENE);
    w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap();
    assert_eq!(w.entities.len(), n);
}
/// Auch die Schritte des Spiels, und ein Shader, der gerade kaputt ist, hält die Szene nicht auf
#[test]
fn steps_of_the_game_follow() {
    let ink = "float3 screen(Pixel p, Values v) { return p.color; }\n";
    let files = [("scenes/s.toml", SCENE), ("scripts/s.luau", ""), ("shaders/ink.slang", ink)];
    let a = game("folgen_shader", &files);
    let mut w = Game::world(&a, "s").unwrap();
    let mut f = Follow::adopt(&w);
    publish(&a, &format!("{SCENE}[[screen]]\nshader = \"ink\"\nstrength = 0.5\n"));
    w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap();
    assert_eq!(w.screen_strength("ink").unwrap(), 0.5);
    let broken = "struct Values {\n double a;\n};\nvoid surface(inout Surface s, Point p, Values v) {}\n";
    let dir = std::env::temp_dir().join("skald_spiel_folgen_shader/games/t/shaders");
    std::fs::write(dir.join("pulse.slang"), broken).unwrap();
    publish(&a, &SCENE.replace("pos = [1, 0, 0]", "pos = [3, 0, 0]"));
    let e = w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap_err();
    assert!(format!("{e:#}").contains("pulse"), "{e:#}");
    assert_eq!(w.get(w.find("b").unwrap()).unwrap().pos.x, 3.0);
    assert!(w.screen_strength("ink").is_err());
}
const YARD: &str = "
[[entity]]
name = \"post\"
model = \"wurm\"
pos = [4, 3, 0]
[[entity]]
name = \"cart\"
model = \"wurm\"
mass = 100
collider = { shape = \"box\", size = [1, 0.5, 2] }
[[rope]]
name = \"line\"
from = [0, 3, 0]
to = [0, 0, 0]
b = \"post\"
[[vehicle]]
body = \"cart\"
wheel = [{ model = \"wurm\", at = [-1, 0, 1] }, { model = \"wurm\", at = [1, 0, 1] }]
[[volume]]
name = \"wind\"
size = [1, 1, 1]
wind = [3, 0, 0]
";
/// Seile, Räder und Räume folgen ihrem Text und den Dingen, an denen sie hängen
#[test]
fn the_yard_follows() {
    let a = game("folgen_hof", &[("scenes/s.toml", YARD), ("scripts/s.luau", "")]);
    let mut w = Game::world(&a, "s").unwrap();
    let mut f = Follow::adopt(&w);
    let look = |w: &World| {
        let v: Vec<_> = w.yard.volumes.iter().map(|v| format!("{:?}", v.desc)).collect();
        (seen(w), v, w.yard.carts.len())
    };
    let texts = [
        // Nur ein Kommentar darüber: Alles bleibt stehen, die Herkunft wandert mit
        format!("# a line more\n{YARD}"),
        YARD.replace("pos = [4, 3, 0]", "pos = [5, 2, 0]"),
        YARD.replace("from = [0, 3, 0]", "from = [1, 3, 0]\nslack = 1.3"),
        YARD.replace("[{ model = \"wurm\", at = [-1, 0, 1] }, ", "["),
        YARD.replace("wind = [3, 0, 0]", "wind = [0, 0, 9]"),
        YARD.split("[[rope]]").next().unwrap().into(),
        YARD.into(),
    ];
    for t in &texts {
        publish(&a, t);
        w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap();
        assert_eq!(look(&w), look(&Game::world(&a, "s").unwrap()), "after\n{t}");
    }
    let ids = |w: &World| w.entities.iter().map(|e| e.id).collect::<Vec<_>>();
    let (before, line) = (ids(&w), w.entities.iter().find(|e| e.tags.iter().any(|t| t == "line")).unwrap());
    assert!(line.origin.as_ref().is_some_and(|o| o.kind == skald_core::scene::ThingKind::Rope));
    publish(&a, &format!("\n{}", YARD.replace("size = [1, 1, 1]", "size = [2, 1, 1]")));
    w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap();
    assert_eq!(ids(&w), before);
}
/// Eine geänderte Zone steht danach einmal da, und ihr Wasser bleibt, wenn sich das der Szene ändert
#[test]
fn zones_follow() {
    let yard = "[[entity]]\nname = \"well\"\ncollider = { shape = \"box\", size = [1, 1, 1] }\n\
                [[water]]\npos = [0, 1, 0]\nsize = [4, 4]\n";
    let zone = "[[zone]]\nscene = \"hof\"\npos = [0, 0, 0]\nsize = [20, 20]\nnear = 60\n";
    let a = game("folgen_zonen", &[("scenes/s.toml", zone), ("scenes/hof.toml", yard), ("scripts/s.luau", "")]);
    let mut w = Game::world(&a, "s").unwrap();
    let mut f = Follow::adopt(&w);
    let texts = [
        zone.replace("pos = [0, 0, 0]", "pos = [5, 0, 0]"),
        format!("{zone}[[water]]\npos = [9, 2, 0]\nsize = [2, 2]\n"),
        String::new(),
        zone.into(),
    ];
    for t in &texts {
        publish(&a, t);
        w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap();
        let new = Game::world(&a, "s").unwrap();
        assert_eq!(seen(&w), seen(&new), "after\n{t}");
        let wet = |w: &World| (w.zones.len(), w.water.list.len());
        assert_eq!(wet(&w), wet(&new), "after\n{t}");
    }
}
/// Ein Auto entsteht mit seinen Rädern neu, und das Ding nach ihm bleibt dasselbe
#[test]
fn cars_follow() {
    let scene = "[[entity]]\nname = \"one\"\ncar = \"own\"\n\
                 [[entity]]\nname = \"post\"\nmodel = \"wurm\"\npos = [6, 0, 0]\n";
    let car = "preset = \"gt\"\n[front]\nwheel = \"wurm\"\n[rear]\nwheel = \"wurm\"\n";
    let a = game("folgen_autos", &[("scenes/s.toml", scene), ("cars/own.toml", car), ("scripts/s.luau", "")]);
    let mut w = Game::world(&a, "s").unwrap();
    let mut f = Follow::adopt(&w);
    let texts = [
        scene.replace("pos = [6, 0, 0]", "pos = [7, 0, 0]"),
        scene.replace("name = \"one\"\n", "name = \"one\"\npos = [3, 0, 0]\n"),
        scene.split("[[entity]]\nname = \"post\"").next().unwrap().into(),
        scene.into(),
    ];
    let post = w.find("post");
    for (i, t) in texts.iter().enumerate() {
        publish(&a, t);
        w.adapt(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap();
        assert_eq!(seen(&w), seen(&Game::world(&a, "s").unwrap()), "after\n{t}");
        let one = w.find("one").and_then(|id| w.car(id)).expect("the car is gone");
        assert_eq!(one.things().count(), 4);
        assert!(i > 1 || w.find("post") == post);
    }
}
