#[allow(dead_code)]
mod support;

use glam::Vec3;
use skald_core::script::Game;
use std::{collections::HashMap, sync::Arc};
use support::{game, run};

const LAND: &str = r#"size = 1024
grid = 4
base = 5
[[region]]
name = "moor"
where = { area = [[200, -100], [400, -100], [400, 100], [200, 100]], soft = 10 }
weather = { rain = 0.8 }
"#;
const SCENE: &str = "land = \"l\"\n[weather]\nstate = \"clear\"\n";
const START: &str = r#"
world:spawn({ name = "home", model = "post", pos = v3(0, 6, 0), far = 40 })
world:spawn({ name = "away", model = "post", pos = v3(300, 6, 0), far = 40 })
world:spawn({ name = "always", model = "post", pos = v3(150, 6, 0) })
"#;

#[test]
fn a_look_from_elsewhere_shows_what_one_would_see_there() {
    let files = [("scenes/s.toml", SCENE), ("scripts/s.luau", START), ("lands/l.toml", LAND)];
    let mut a = game("lookout", &files);
    a.models.insert("post".into(), Arc::new(Default::default()));
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 2);
    let mut w = g.world.borrow_mut();
    (w.cam.pos, w.cam.target) = (Vec3::new(0.0, 8.0, 10.0), Vec3::ZERO);
    let (mesh, slots) = (HashMap::from([("post".to_string(), 0)]), HashMap::new());
    let ids = ["home", "away", "always"].map(|n| w.find(n).unwrap());
    let there = |v: &skald_render::View| ids.map(|id| v.instances.iter().any(|i| i.id == id));
    let home = w.view(&mesh, &slots);
    assert_eq!((there(&home), home.air.gpu.rain), ([true, false, true], 0.0));
    let cam = skald_render::Camera { pos: Vec3::new(300.0, 8.0, 10.0), target: Vec3::new(300.0, 6.0, 0.0), ..w.cam };
    let moor = w.view_from(&cam, &mesh, &slots);
    assert_eq!(there(&moor), [false, true, true]);
    assert!(moor.air.gpu.rain > 0.5, "the weather of the region is missing: {}", moor.air.gpu.rain);
    let again = w.view(&mesh, &slots);
    assert_eq!((there(&again), again.air.gpu.rain), ([true, false, true], 0.0), "the player's view stays");
}
