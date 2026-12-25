use crate::{
    assets::Assets,
    input::Input,
    scene::{EntityDesc, LightDesc, SceneDesc, object::Place},
    world::{AttachTo, World},
};
use glam::{Quat, Vec3};
use std::collections::HashMap;

fn chain(count: usize) -> (World, Vec<u32>) {
    let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 7).unwrap();
    let light = Some(LightDesc { power: Some(5.0), ..Default::default() });
    let d = EntityDesc { light, ..Default::default() };
    let ids: Vec<u32> = (0..count).map(|_| w.spawn(&d).unwrap()).collect();
    for p in ids.windows(2) {
        w.hang_below(p[1], Some(p[0]), Place::at(Vec3::Y), AttachTo::Root).unwrap();
    }
    w.settle();
    (w, ids)
}
fn shown(w: &World) -> Vec<bool> {
    let shown: Vec<bool> = w.entities.iter().map(|e| e.is_drawn()).collect();
    assert_eq!(shown, w.entities.iter().map(|e| !w.hidden(e)).collect::<Vec<_>>());
    assert_eq!(shown.iter().filter(|on| **on).count(), w.lights(&HashMap::new()).0.len());
    shown
}

#[test]
fn a_parent_that_is_hidden_or_off_takes_everything_below_out_of_the_picture() {
    let (mut w, ids) = chain(4);
    assert_eq!(shown(&w), [true; 4]);
    w.get_mut(ids[1]).unwrap().visible = false;
    w.settle();
    assert_eq!(shown(&w), [true, false, false, false]);
    assert!(w.get(ids[3]).unwrap().visible);
    w.get_mut(ids[1]).unwrap().visible = true;
    w.tree.switch(ids[2], false);
    w.settle();
    assert_eq!(shown(&w), [true, true, false, false]);
    assert!(w.get(ids[3]).unwrap().is_off() && !w.get(ids[1]).unwrap().is_off());
    w.let_go(ids[3]);
    w.settle();
    assert_eq!(shown(&w), [true, true, false, true]);
    w.tree.switch(ids[2], true);
    w.settle();
    assert_eq!(shown(&w), [true; 4]);
}
#[test]
fn removing_takes_everything_below() {
    let (mut w, ids) = chain(5);
    w.remove(ids[2]);
    assert_eq!(w.entities.iter().map(|e| e.id).collect::<Vec<_>>(), ids[..2]);
    w.remove(ids[0]);
    assert!(w.entities.is_empty() && w.tree.is_empty());
}
#[test]
fn a_place_is_right_before_the_tree_has_settled() {
    let (mut w, ids) = chain(4);
    let turn = Quat::from_rotation_z(0.4);
    w.get_mut(ids[0]).unwrap().rot = turn;
    w.place_object(ids[1], Place { rot: turn, ..Place::at(Vec3::X) });
    let early: Vec<Place> = ids.iter().map(|id| w.place_now(*id)).collect();
    assert!(early[1].pos.abs_diff_eq(Vec3::X, 1e-5));
    w.settle();
    for (id, early) in ids.iter().zip(early) {
        assert!(w.get(*id).unwrap().world_place().is_near(early, 1e-5), "{early:?}");
    }
    w.get_mut(ids[0]).unwrap().pos = Vec3::Z * 4.0;
    let there = w.place_now(ids[3]);
    w.let_go(ids[3]);
    w.settle();
    let e = w.get(ids[3]).unwrap();
    assert!(e.world_place() == there && !e.is_child() && there.pos.z > 3.0);
}
#[test]
fn a_loose_thing_that_was_attached_follows_and_one_below_a_parent_does_not() {
    let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 7).unwrap();
    let ids: Vec<u32> = (0..3).map(|_| w.spawn(&EntityDesc::default()).unwrap()).collect();
    for id in &ids[1..] {
        let e = w.get_mut(*id).unwrap();
        e.body = Some(crate::world::Body {
            desc: Default::default(),
            mass: 2.0,
            on: false,
            at: Default::default(),
            rode: Default::default(),
        });
    }
    w.hang_on(ids[1], ids[0], None, Vec3::Y, Vec3::ZERO).unwrap();
    w.hang_below(ids[2], Some(ids[0]), Place::at(Vec3::Y), AttachTo::Root).unwrap();
    w.get_mut(ids[0]).unwrap().pos = Vec3::X;
    w.settle();
    assert_eq!([1, 2].map(|k| w.get(ids[k]).unwrap().pos), [Vec3::new(1.0, 1.0, 0.0), Vec3::Y]);
    assert!(w.hung(ids[1]).is_some() && w.hung(ids[2]).is_none());
}
#[test]
fn going_back_restores_the_tree() {
    let (mut w, ids) = chain(4);
    let step = |w: &mut World| {
        w.begin(Input { dt: 1.0 / 60.0, ..Default::default() });
        w.step();
    };
    step(&mut w);
    w.begin_round();
    let look = |w: &World| -> Vec<_> { w.entities.iter().map(|e| (e.id, e.world_place(), e.bond)).collect() };
    let go = |w: &mut World| {
        w.get_mut(ids[0]).unwrap().pos += Vec3::X;
        step(w);
        w.let_go(ids[2]);
        w.hang_in_place(ids[2], Some(ids[0])).unwrap();
        step(w);
        w.remove(ids[1]);
        step(w);
    };
    let (start, first) = (w.keep(), look(&w));
    go(&mut w);
    let (end, last) = (w.keep(), look(&w));
    w.go_back(&start);
    assert_eq!((look(&w), w.tree.parent(ids[2])), (first, Some(ids[1])));
    go(&mut w);
    assert_eq!(look(&w), last);
    w.go_back(&start);
    w.go_back(&end);
    assert_eq!((look(&w), w.tree.parent(ids[2])), (last, Some(ids[0])));
}
#[test]
fn what_a_script_made_below_a_parent_hangs_there_again_after_going_back() {
    let (mut w, ids) = chain(2);
    let step = |w: &mut World| {
        w.begin(Input { dt: 1.0 / 60.0, ..Default::default() });
        w.step();
    };
    step(&mut w);
    w.begin_round();
    let start = w.keep();
    let make = |w: &mut World| {
        let [leaf, twig] = [0, 1].map(|_| w.spawn(&EntityDesc::default()).unwrap());
        w.hang_below(leaf, Some(twig), Place::at(Vec3::X), AttachTo::Root).unwrap();
        w.hang_below(twig, Some(ids[1]), Place::at(Vec3::Z), AttachTo::Root).unwrap();
        step(w);
        (leaf, twig)
    };
    let look = |w: &World| -> Vec<_> { w.entities.iter().map(|e| (e.id, e.world_place(), e.bond)).collect() };
    let (leaf, twig) = make(&mut w);
    let (made, then) = (w.keep(), look(&w));
    assert_eq!(w.get(leaf).unwrap().pos, Vec3::new(1.0, 1.0, 1.0));
    w.remove(twig);
    w.get_mut(ids[0]).unwrap().pos += Vec3::X;
    step(&mut w);
    assert!(w.get(leaf).is_none());
    w.go_back(&made);
    assert_eq!((look(&w), w.tree.parent(leaf), w.tree.parent(twig)), (then.clone(), Some(twig), Some(ids[1])));
    w.get_mut(ids[0]).unwrap().pos += Vec3::X;
    step(&mut w);
    assert_eq!(w.get(leaf).unwrap().pos, Vec3::new(2.0, 1.0, 1.0));
    w.go_back(&start);
    assert_eq!((w.entities.len(), w.tree.children(ids[1]).len()), (2, 0));
    assert_eq!(make(&mut w), (leaf, twig));
    assert_eq!(look(&w), then);
}
#[test]
fn a_parent_without_size_leaves_no_broken_numbers_and_grows_back_with_its_children() {
    let (mut w, ids) = chain(3);
    let late = w.add("", "");
    let before: Vec<Place> = ids.iter().map(|id| w.get(*id).unwrap().world_place()).collect();
    w.get_mut(ids[0]).unwrap().scale = Vec3::ZERO;
    w.settle();
    w.hang_in_place(late, Some(ids[1])).unwrap();
    w.place_object(late, Place::at(Vec3::X));
    w.settle();
    for e in w.entities.iter() {
        assert!(e.pos.is_finite() && e.rot.is_normalized() && e.scale.is_finite(), "{:?}", e.world_place());
    }
    assert_eq!(w.get(ids[2]).unwrap().scale, Vec3::ZERO);
    w.get_mut(ids[0]).unwrap().scale = Vec3::ONE;
    w.settle();
    let after: Vec<Place> = ids.iter().map(|id| w.get(*id).unwrap().world_place()).collect();
    assert_eq!(after, before);
}
