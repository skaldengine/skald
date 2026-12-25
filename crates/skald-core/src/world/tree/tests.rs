use super::{Stage, Tree};
use crate::{
    assets::Assets,
    input::Input,
    scene::{EntityDesc, SceneDesc, object::Place},
    world::{AttachTo, World},
};
use glam::{Quat, Vec3};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct Paper {
    places: BTreeMap<u32, Place>,
    free: BTreeSet<u32>,
}
impl Stage for Paper {
    fn place(&self, id: u32) -> Place {
        self.places.get(&id).copied().unwrap_or_default()
    }
    fn put(&mut self, id: u32, place: Place) {
        self.places.insert(id, place);
    }
    fn is_free(&self, id: u32) -> bool {
        self.free.contains(&id)
    }
    fn socket(&self, id: u32, _: AttachTo) -> Place {
        self.place(id)
    }
}
fn at(x: f32, y: f32, z: f32) -> Place {
    Place::at(Vec3::new(x, y, z))
}
fn hang(t: &mut Tree, id: u32, parent: u32) {
    t.hang(id, Some(parent), at(1.0, 0.0, 0.0), AttachTo::Root).unwrap();
}
fn world(count: usize) -> (World, Vec<u32>) {
    let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 7).unwrap();
    let ids = (0..count).map(|_| w.spawn(&EntityDesc::default()).unwrap()).collect();
    (w, ids)
}
fn step(w: &mut World) {
    w.begin(Input { dt: 1.0 / 60.0, ..Default::default() });
    w.step();
}
fn pos(w: &World, id: u32) -> Vec3 {
    w.get(id).unwrap().pos
}

#[test]
fn a_child_may_have_a_smaller_number_than_its_parent() {
    let (mut t, mut paper) = (Tree::default(), Paper::default());
    hang(&mut t, 1, 5);
    hang(&mut t, 5, 9);
    hang(&mut t, 2, 5);
    paper.put(9, Place { rot: Quat::from_rotation_y(90f32.to_radians()), ..at(10.0, 0.0, 0.0) });
    assert_eq!(t.settle(&mut paper), 4);
    assert!(paper.place(1).pos.abs_diff_eq(Vec3::new(10.0, 0.0, -2.0), 1e-5), "{:?}", paper.place(1));
    assert_eq!((t.stretch(9), t.stretch(2)), (vec![9, 5, 1, 2], vec![2]));
    assert_eq!((t.children(5), t.above(1).collect::<Vec<_>>()), (&[1, 2][..], vec![5, 9]));
}

#[test]
fn what_moves_by_itself_does_not_follow() {
    let (mut t, mut paper) = (Tree::default(), Paper::default());
    hang(&mut t, 2, 1);
    paper.free.insert(2);
    paper.put(2, at(7.0, 0.0, 0.0));
    paper.put(1, at(3.0, 0.0, 0.0));
    t.settle(&mut paper);
    assert_eq!((paper.place(2).pos.x, t.link(2).local.pos.x), (7.0, 4.0));
}

#[test]
fn nothing_hangs_below_itself_or_too_deep() {
    let mut t = Tree::default();
    (2..=64).for_each(|id| hang(&mut t, id, id - 1));
    assert!(t.hang(65, Some(64), Place::default(), AttachTo::Root).is_err());
    assert!(t.hang(1, Some(64), Place::default(), AttachTo::Root).is_err());
    assert!(t.hang(1, Some(1), Place::default(), AttachTo::Root).is_err());
    assert_eq!((t.parent(64), t.parent(1)), (Some(63), None));
}

#[test]
fn off_and_gone_go_down_the_tree() {
    let mut t = Tree::default();
    hang(&mut t, 2, 1);
    hang(&mut t, 3, 2);
    hang(&mut t, 4, 1);
    t.switch(2, false);
    assert_eq!([1, 2, 3, 4].map(|id| t.is_active(id)), [true, false, false, true]);
    t.switch(1, false);
    t.switch(2, true);
    assert!(!t.is_active(3));
    t.switch(1, true);
    assert!(t.is_active(3));
    assert_eq!(t.remove(2), [2, 3]);
    assert_eq!((t.children(1), t.parent(3)), (&[4][..], None));
    assert_eq!(t.remove(1), [1, 4]);
    assert!(t.is_empty());
}

#[test]
fn a_new_parent_leaves_the_child_where_it_is() {
    let (mut w, ids) = world(3);
    let [car, lamp, house] = ids[..] else { panic!() };
    w.place_object(car, Place { scale: Vec3::splat(2.0), ..at(10.0, 0.0, 0.0) });
    w.hang_below(lamp, Some(car), at(0.0, 1.0, 0.0), AttachTo::Root).unwrap();
    assert_eq!(pos(&w, lamp), Vec3::new(10.0, 2.0, 0.0));
    w.hang_in_place(lamp, Some(house)).unwrap();
    assert_eq!((pos(&w, lamp), w.tree.link(lamp).local.pos), (Vec3::new(10.0, 2.0, 0.0), Vec3::new(10.0, 2.0, 0.0)));
    w.hang_in_place(lamp, None).unwrap();
    assert_eq!((pos(&w, lamp), w.tree.link(lamp).parent), (Vec3::new(10.0, 2.0, 0.0), None));
    assert!(w.hang_in_place(lamp, Some(9999)).is_err());
}

#[test]
fn a_step_of_the_world_takes_the_children_along() {
    let (mut w, ids) = world(2);
    let [car, lamp] = ids[..] else { panic!() };
    w.hang_below(lamp, Some(car), at(0.0, 1.0, 0.0), AttachTo::Root).unwrap();
    w.place_object(car, at(5.0, 0.0, 0.0));
    step(&mut w);
    assert_eq!(pos(&w, lamp), Vec3::new(5.0, 1.0, 0.0));
    w.place_object(lamp, at(5.0, 4.0, 0.0));
    step(&mut w);
    assert_eq!((pos(&w, lamp).y, w.tree.link(lamp).local.pos.y), (4.0, 4.0));
    w.place_locally(lamp, at(0.0, 2.0, 0.0));
    assert_eq!(pos(&w, lamp), Vec3::new(5.0, 2.0, 0.0));
}
