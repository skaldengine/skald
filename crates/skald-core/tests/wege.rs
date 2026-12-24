//! Dasselbe Ding kann auf mehreren Wegen in die Welt kommen: aus der Szene, einer Zeile, einem Prefab, einer Zone, dem
//! Spielstand. Es soll überall dasselbe können.
mod hilfe;

use hilfe::{game, run};
use skald_core::{assets::Assets, script::Game};

fn begin(name: &str, scene: &str, more: &[(&str, &str)]) -> (Assets, Game) {
    let files = [&[("scenes/s.toml", scene), ("scripts/s.luau", "")][..], more].concat();
    let a = game(name, &files);
    let g = Game::new(&a, "s", Default::default()).unwrap();
    (a, g)
}
#[test]
fn a_row_burns_and_floats_like_a_single_thing() {
    let rows = |k: &str| format!("[[place]]\n{k}\nrows = \"\"\"\n0 0 0\n5 0 0\n\"\"\"\n");
    let fires = rows("model = \"wurm\"\neffect = \"campfire\"");
    let (a, mut g) = begin("wege_zeilen", &format!("{fires}{}", rows("model = \"wurm\"\nboat = {}")), &[]);
    run(&mut g, &a, 2);
    let w = g.world.borrow();
    assert_eq!(w.fx.sources.len(), 2);
    assert_eq!(w.entities.iter().filter(|e| e.boat.is_some()).count(), 2);
}
#[test]
fn a_thing_of_the_scene_that_is_saved_comes_back_once() {
    let (a, mut g) = begin("wege_stand", "[[entity]]\nname = \"chest\"\nsave = true\nlight = {}\n", &[]);
    g.eval("world:find('chest').pos = v3(3, 0, 0)").unwrap();
    run(&mut g, &a, 2);
    let store = g.world.borrow_mut().kept(true);
    let g = Game::new(&a, "s", store).unwrap();
    let at: Vec<f32> = g.world.borrow().entities.iter().map(|e| e.pos.x).collect();
    assert_eq!(at, [3.0]);
}
#[test]
fn a_prefab_from_a_script_brings_its_ropes_and_rooms() {
    let lantern = "[[entity]]\nname = \"lamp\"\npos = [0, 2, 0]\nmass = 4\ncollider = { shape = \"sphere\", \
                   size = [0.1] }\n[[joint]]\nname = \"line\"\nkind = \"rope\"\na = \"lamp\"\nto = [0, 4, 0]\n\
                   [[volume]]\nname = \"warm\"\npos = [0, 2, 0]\nsize = [1, 1, 1]\n";
    let script = "function start()\n first = world:spawn{ prefab = 'lantern' }\n\
                  second = world:spawn{ prefab = 'lantern', pos = v3(10, 0, 0) }\nend\n";
    let more = [("prefabs/lantern.toml", lantern), ("scripts/s.luau", script)];
    let (a, mut g) = begin("wege_prefab", "preload = [\"lantern\"]\n", &more);
    run(&mut g, &a, 90);
    let lamps = |g: &Game| -> Vec<glam::Vec3> {
        g.world.borrow().entities.iter().filter(|e| e.name == "lamp").map(|e| e.pos).collect()
    };
    let rooms = |g: &Game| -> Vec<f32> { g.world.borrow().yard.volumes.iter().map(|v| v.desc.pos.x).collect() };
    let at = lamps(&g);
    assert!(at.len() == 2 && at.iter().all(|p| (p.y - 2.0).abs() < 0.1), "one of the lamps fell: {at:?}");
    assert_eq!(rooms(&g), [0.0, 10.0]);
    g.eval("second.pos = v3(10.5, 0, 0)").unwrap();
    run(&mut g, &a, 2);
    assert_eq!(rooms(&g), [0.0, 10.5]);
    // Was lose ist, bleibt da und fällt
    g.eval("second:remove()").unwrap();
    run(&mut g, &a, 60);
    assert_eq!(rooms(&g), [0.0]);
    let at = lamps(&g);
    assert!(at.len() == 2 && (at[0].y - 2.0).abs() < 0.1 && at[1].y < 1.0, "{at:?}");
}
