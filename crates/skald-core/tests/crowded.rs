#[allow(dead_code)]
mod support;

use skald_core::script::Game;
use skald_render::MAX_INST;
use std::{collections::HashMap, fmt::Write, sync::Arc};
use support::{game, run};

const MORE: u32 = 700;

fn seen(name: &str, far: &str) -> (usize, u32) {
    let mut scene = format!("[[place]]\nmodel = \"post\"\n{far}\nrows = \"\"\"\n");
    (0..MAX_INST + MORE).for_each(|k| writeln!(scene, "{} 0 0", k as f32 * 0.5).unwrap());
    scene.push_str("\"\"\"\n");
    let mut a = game(name, &[("scenes/s.toml", &scene), ("scripts/s.luau", "")]);
    a.models.insert("post".into(), Arc::new(Default::default()));
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 1);
    let v = g.world.borrow().view(&HashMap::from([("post".into(), 0)]), &Default::default());
    (v.instances.len(), v.left_out)
}

#[test]
fn a_picture_says_how_many_things_it_lacks() {
    assert_eq!(seen("crowded", ""), (MAX_INST as usize, MORE));
}
#[test]
fn what_far_hides_is_not_missing() {
    let (shown, left_out) = seen("crowded_far", "far = 50");
    assert!((50..200).contains(&shown) && left_out == 0, "{shown} {left_out}");
}
