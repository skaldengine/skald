#[allow(dead_code)]
mod hilfe;
#[allow(dead_code)]
#[path = "laufen/hilfe.rs"]
mod leib;

use hilfe::{game, run};
use skald_asset::MeshInfo;
use skald_core::{assets::Assets, script::Game};
use skald_render::{KEYED, Lamp};
use std::sync::Arc;

const SCENE: &str = "
[camera]
pos = [0, 1.6, 4]
target = [0, 1.2, 0]
[env]
sun_strength = 3
sun_angle = 0
sun_height = 30
[[entity]]
name = \"hero\"
character = \"mensch\"
[[entity]]
name = \"extra\"
character = \"plain\"
pos = [2, 0, 0]
";
const CLIPS: &str = "[steht]\nloop = true\nkey = [{ t = 0, hips = [0, -0.02, 0] }, { t = 2 }]\n";
const WHO: &str = "model = \"mensch\"\nanims = \"a\"\nidle = \"steht\"\nradius = 0.3\nheight = 1.8\n";

fn stage(name: &str, own: &str, scene: &str) -> (Game, Assets) {
    let (who, scene) = (format!("{WHO}[key_light]\n{own}"), format!("{SCENE}{scene}"));
    let files = [
        ("scenes/s.toml", &scene[..]),
        ("scripts/s.luau", ""),
        ("characters/mensch.toml", &who),
        ("characters/plain.toml", WHO),
        ("anims/a.toml", CLIPS),
    ];
    let mut a = game(name, &files);
    let mut m = MeshInfo::default();
    m.bones = leib::bones();
    a.models.insert("mensch".into(), Arc::new(m));
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 2);
    (g, a)
}
fn lamps(g: &Game, seen: Option<(u32, f32)>, times: usize) -> Vec<Lamp> {
    let mut w = g.world.borrow_mut();
    let cam = w.cam;
    (0..times).for_each(|_| w.step_keys(&cam, seen));
    let mut all = w.view(&Default::default(), &Default::default()).lights;
    all.retain(|l| l.channels == KEYED);
    all
}

#[test]
fn a_figure_gets_three_lamps_and_the_others_none() {
    let (mut g, _) = stage("key_three", "", "");
    let all = lamps(&g, None, 1);
    assert_eq!(all.len(), 3);
    let hero = g.world.borrow().find("hero").unwrap();
    assert_eq!(g.world.borrow().view(&Default::default(), &Default::default()).probe.unwrap().id, hero);
    let (key, rim, fill) = (&all[0], &all[1], &all[2]);
    assert!(key.pos.x > 0.5, "{:?}", key.pos);
    assert!(rim.pos.z < -0.5 && fill.pos.z > 0.5, "{:?} {:?}", rim.pos, fill.pos);
    g.eval("world:find('hero').key_light = 0").unwrap();
    assert!(lamps(&g, None, 1).is_empty());
}

#[test]
fn the_scene_has_the_last_word() {
    let bright = |own: &str, scene: &str, name: &str| lamps(&stage(name, own, scene).0, None, 1)[1].color.length();
    let usual = bright("rim = 1", "", "key_own");
    let more = bright("rim = 1", "[key_light]\nrim = 2", "key_scene");
    assert!((more / usual - 2.0).abs() < 1e-3, "{usual} {more}");
    assert!(lamps(&stage("key_far", "", "[key_light]\nfar = 2").0, None, 1).is_empty());
}

#[test]
fn a_figure_that_melts_into_the_background_gets_a_brighter_rim() {
    let (g, _) = stage("key_adapt", "", "");
    let hero = g.world.borrow().find("hero").unwrap();
    let before = lamps(&g, None, 1)[1].color.length();
    let after = lamps(&g, Some((hero, 0.0)), 300)[1].color.length();
    assert!((after / before - 1.5f32.exp2()).abs() < 0.05, "{before} {after}");
}

#[test]
fn a_mistyped_key_is_named() {
    let files = [("scenes/s.toml", "[key_light]\nrim = -1"), ("scripts/s.luau", "")];
    let a = game("key_wrong", &files);
    let e = format!("{:#}", Game::new(&a, "s", Default::default()).err().unwrap());
    assert!(e.contains("scenes/s.toml") && e.contains("key_light.rim"), "{e}");
}
