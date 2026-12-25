use crate::{
    assets::Assets,
    input::Input,
    scene::{SceneDesc, object::Place},
    world::{AttachTo, World},
};
use glam::Vec3;

const PARTS: usize = 8;

fn world() -> World {
    World::new(&Assets::bare(), "bare", SceneDesc::default(), 7).unwrap()
}
fn hang(w: &mut World, id: u32, up: u32) {
    w.hang_below(id, Some(up), Place::at(Vec3::Y), AttachTo::Root).unwrap();
}
fn cars(count: usize) -> World {
    let mut w = world();
    for _ in 0..count {
        let car = w.add("", "");
        for _ in 1..PARTS {
            let part = w.add("", "");
            hang(&mut w, part, car);
        }
    }
    assert_eq!(w.settle_tree(), count * PARTS);
    w
}
fn shift(w: &mut World, car: usize) {
    w.entities[car * PARTS].pos += Vec3::X;
}

#[test]
fn what_rests_is_not_visited() {
    let mut w = cars(6_250);
    assert_eq!((w.entities.len(), w.settle_tree()), (50_000, 0));
    shift(&mut w, 4_000);
    assert_eq!(w.settle_tree(), 8);
    assert_eq!(w.entities[4_000 * PARTS + 7].pos, Vec3::new(1.0, 1.0, 0.0));
    (0..1_000).for_each(|k| shift(&mut w, k * 6));
    assert_eq!((w.settle_tree(), w.settle_tree()), (8_000, 0));
}
#[test]
fn a_chain_is_visited_once_from_where_it_moved() {
    let mut w = world();
    let ids: Vec<u32> = (0..60).map(|_| w.add("", "")).collect();
    ids.windows(2).for_each(|p| hang(&mut w, p[1], p[0]));
    assert_eq!((w.settle_tree(), w.settle_tree()), (60, 0));
    w.entities[0].pos = Vec3::X;
    assert_eq!(w.settle_tree(), 60);
    assert_eq!(w.entities[59].pos, Vec3::new(1.0, 59.0, 0.0));
    w.entities[45].glow = 2.0;
    w.entities[50].glow = 2.0;
    assert_eq!(w.settle_tree(), 15);
}
#[test]
fn steps_at_rest_visit_nothing_and_steps_in_motion_take_no_new_memory() {
    let mut w = cars(20);
    let step = |w: &mut World| {
        w.begin(Input { dt: 1.0 / 60.0, ..Default::default() });
        w.step();
    };
    (0..4).for_each(|_| step(&mut w));
    assert_eq!((w.settle_tree(), w.entities.next_touched(0)), (0, None));
    let room = |w: &World| {
        let t = &w.tree;
        [t.nodes.capacity(), t.touched.capacity(), t.open.capacity(), t.loose.capacity(), t.slot.capacity()]
    };
    (0..20).for_each(|k| shift(&mut w, k));
    step(&mut w);
    let before = (room(&w), w.tree.nodes.len());
    for _ in 0..50 {
        (0..20).for_each(|k| shift(&mut w, k));
        step(&mut w);
    }
    assert_eq!((room(&w), w.tree.nodes.len()), before);
}
