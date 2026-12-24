//! Zonen mit `stand_in = "auto"`: Aus dem Ort selbst entsteht das Netz, das ihn von weitem zeigt.
mod hilfe;

use glam::{Vec3, Vec3Swizzles};
use hilfe::{game, run};
use skald_asset::{RawMesh, Vertex, pack_normal};
use skald_core::{
    assets::{Assets, Far, is_outlook},
    files::Workspace,
    script::Game,
};

const WORLD: &str = r#"
[camera]
pos = [0, 2, 0]
target = [0, 2, -1]
[[zone]]
scene = "hof"
pos = [600, 0, 0]
size = [40, 40]
near = 100
stand_in = "auto"
[[zone]]
scene = "hof"
pos = [-600, 0, 0]
size = [40, 40]
near = 100
stand_in = "auto"
"#;
const FARM: &str = r#"
[[place]]
model = "haus"
rows = """
0  0 0
12 0 5 30
"""
"#;
const MATS: &str = "[putz]\na = { set = \"\", tint = [0.8, 0.7, 0.6], metal = 0 }\n";
const SCRIPT: &str = r#"
ziel = nil
function tick() if ziel then cam.pos = v3(math.clamp(ziel, cam.pos.x - 2, cam.pos.x + 2), 2, 0) end end
"#;

/// Ein Würfel von sechs Metern
fn house() -> RawMesh {
    let mut m = RawMesh { materials: vec!["putz".into()], ..Default::default() };
    for k in 0..6 {
        let mut n = Vec3::ZERO;
        n[k / 2] = if k % 2 == 0 { 1.0 } else { -1.0 };
        let (u, first) = (n.yzx(), m.vertices.len() as u32);
        let v = n.cross(u);
        for (a, b) in [(-3.0, -3.0), (3.0, -3.0), (3.0, 3.0), (-3.0, 3.0)] {
            let pos = (n * 3.0 + u * a + v * b + Vec3::Y * 3.0).into();
            m.vertices.push(Vertex { pos, normal: pack_normal(n), color: [255, 255, 128, 0], ..Default::default() });
        }
        m.indices.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
        m.tri_material.extend([0, 0]);
    }
    m
}

fn open(name: &str, far: Far) -> Assets {
    let root = std::env::temp_dir().join(format!("skald_spiel_{name}"));
    let mut a = Assets::open(&Workspace::flat(root), "t").unwrap();
    a.far = far;
    a
}
fn world(name: &str, far: Far) -> (Assets, Game) {
    let files = [
        ("scenes/s.toml", WORLD),
        ("scenes/hof.toml", FARM),
        ("scripts/s.luau", SCRIPT),
        ("materials.toml", MATS),
        ("models/.keep", ""),
    ];
    let mut a = game(name, &files);
    house().save(&a.game.join("models/haus.skraw")).unwrap();
    a.far = far;
    a.load_infos(&["haus".to_string()].into()).unwrap();
    let g = begin(&a);
    (a, g)
}
fn begin(a: &Assets) -> Game {
    let mut a = a.clone();
    a.load_infos(&["haus".to_string()].into()).unwrap();
    Game::new(&a, "s", Default::default()).unwrap()
}
/// Name, Deckung und Sichtbarkeit der Fernsichten
fn faces(g: &Game) -> Vec<(String, f32, bool)> {
    let w = g.world.borrow();
    let all = w.entities.iter().filter(|e| is_outlook(&e.model));
    all.map(|e| (e.model.clone(), 1.0 + e.dissolve, e.visible)).collect()
}

#[test]
fn a_zone_becomes_its_own_far_view() {
    let (a, g) = world("fernsicht", Far::Now);
    let all = faces(&g);
    assert_eq!(all.len(), 2);
    assert_eq!(all[0], all[1], "two farms on the same ground share one");
    let name = all[0].0.clone();
    let need = g.world.borrow().zone_needs().0;
    assert!(need.models.contains(&name) && need.sets.contains(&name), "{need:?}");
    let m = a.cook.mesh_info(&name).unwrap();
    assert_eq!(m.materials, [name.clone()]);
    // Zwei Häuser, das zweite steht zwölf Meter weiter
    assert!(m.max.x > 14.0 && m.min.x < -2.5 && (m.max.y - 6.0).abs() < 0.3, "{:?} {:?}", m.min, m.max);
    let set = a.cook.set(&name).unwrap();
    let c = set[0].mean;
    assert!(c[0] > c[2], "the plaster is warm: {c:?}");
    assert_eq!(a.outlook_materials([&name].into_iter())[0].1.a.set, name);
    // Beim zweiten Mal liegt sie schon da
    let old = std::fs::metadata(a.cook.mesh_files(&name).1).unwrap().modified().unwrap();
    let b = open("fernsicht", Far::Later);
    assert_eq!(faces(&begin(&b))[0].0, name);
    assert_eq!(std::fs::metadata(b.cook.mesh_files(&name).1).unwrap().modified().unwrap(), old);
    // Steht dort etwas anderes, ist es eine andere
    std::fs::write(a.game.join("scenes/hof.toml"), FARM.replace("12 0 5", "15 0 5")).unwrap();
    assert_ne!(faces(&begin(&open("fernsicht", Far::Now)))[0].0, name);
}
#[test]
fn it_fades_when_the_real_zone_is_there_and_is_back_before_it_goes() {
    let (a, mut g) = world("fernsicht_wechsel", Far::Now);
    let here = |g: &Game| g.world.borrow().zones[0].is_here();
    g.eval("ziel = 560").unwrap();
    let mut n = 0;
    while !here(&g) {
        run(&mut g, &a, 1);
        n += 1;
        assert!(n < 600 && faces(&g)[0].2);
    }
    run(&mut g, &a, 10);
    let k = faces(&g)[0].1;
    assert!(k > 0.5 && k < 0.95, "halfway there: {k}");
    run(&mut g, &a, 60);
    assert!(!faces(&g)[0].2 && faces(&g)[1].2);
    g.eval("ziel = 0").unwrap();
    while here(&g) {
        run(&mut g, &a, 1);
        n += 1;
        assert!(n < 2000);
    }
    // Die Häuser stehen noch, solange die Fernsicht zurückkommt
    let houses = |g: &Game| g.world.borrow().entities.iter().filter(|e| e.model == "haus").count();
    run(&mut g, &a, 10);
    assert!(houses(&g) == 2 && faces(&g)[0].2);
    run(&mut g, &a, 60);
    assert_eq!((houses(&g), faces(&g)[0].1), (0, 1.0));
}
#[test]
fn without_a_picture_nothing_is_made_but_the_numbers_stay() {
    let (_, g) = world("fernsicht_blind", Far::Never);
    let (_, seen) = world("fernsicht_bild", Far::Now);
    assert!(faces(&g).is_empty() && faces(&seen).len() == 2);
    let ids = |g: &Game| g.world.borrow().entities.iter().map(|e| e.id).collect::<Vec<_>>();
    assert_eq!(ids(&g), ids(&seen));
}
