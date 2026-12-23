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
            format!("{} {} {:?} {:?} {:?} {} {solid:?} {from:?}", e.name, e.model, e.pos, e.rot, e.scale, e.glow)
        })
        .collect();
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
        SCENE.replace("4 5 6\n", ""),
        SCENE.replace("4 5 6\n", "4 5 6 90\n1 1 1\n2 2 2\n"),
        SCENE.replace("name = \"a\"\n", "name = \"c\"\nscale = 3\n"),
        SCENE.replace("[[place]]", "[[entity]]\nmodel = \"wurm\"\n[[place]]\nglow = 1"),
        SCENE.replace("count = 20", "count = 5"),
        SCENE.split("[[place]]").next().unwrap().into(),
        "[[light]]\n".into(),
        SCENE.into(),
    ];
    for t in &texts {
        publish(&a, t);
        w.follow(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap();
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
    let d = w.follow(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap();
    assert_eq!((d.made, d.gone, d.kept), (0, 0, 2));
    assert_eq!(w.entities.iter().map(|e| e.id).collect::<Vec<_>>(), ids);
}
#[test]
fn a_mistake_costs_only_itself() {
    let a = game("folgen_fehler", &[("scenes/s.toml", SCENE), ("scripts/s.luau", "")]);
    let mut w = Game::world(&a, "s").unwrap();
    let (mut f, n) = (Follow::adopt(&w), w.entities.len());
    publish(&a, &SCENE.replacen("model = \"wurm\"", "model = \"nichts\"", 1));
    let e = w.follow(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap_err();
    assert!(format!("{e:#}").contains("nichts"), "{e:#}");
    assert_eq!(w.entities.len(), n - 1);
    publish(&a, SCENE);
    w.follow(&a, &mut f, SceneDesc::load(&a, "s").unwrap()).unwrap();
    assert_eq!(w.entities.len(), n);
}
