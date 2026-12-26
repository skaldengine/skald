use super::*;
use crate::{
    assets::Assets,
    scene::{SceneDesc, object::Place},
    world::{AttachTo, World},
};
use glam::Vec3;
fn world(n: usize) -> World {
    let mut w = World::new(&Assets::bare(), "bare", SceneDesc::default(), 7).unwrap();
    for i in 0..n {
        w.add(&if i % 10 == 3 { format!("n{i}") } else { String::new() }, "");
    }
    w
}
#[test]
fn what_was_hidden_has_no_way_behind_it() {
    let mut w = world(3);
    w.entities.begin();
    assert!(w.entities[1].shown);
    w.entities[1].visible = false;
    w.entities.begin();
    assert!(!w.entities[1].shown);
    (w.entities[1].visible, w.entities[1].pos) = (true, Vec3::X);
    assert!(!w.entities[1].shown, "the picture in which it appears");
    w.entities.begin();
    assert!(w.entities[1].shown);
}
#[test]
fn only_what_was_touched_is_looked_at() {
    let mut w = world(100);
    w.entities.begin();
    w.entities.begin();
    let moving = |w: &World| {
        let (mut k, mut all) = (0, vec![]);
        while let Some(i) = w.entities.next_touched(k) {
            all.push(i);
            k = i + 1;
        }
        all
    };
    assert_eq!(moving(&w), [0usize; 0]);
    w.entities[40].pos = Vec3::X;
    w.entities[99].pos = Vec3::X;
    assert_eq!(moving(&w), [40, 99]);
    assert_eq!(w.entities[40].prev.w_axis.x, 0.0);
    w.entities.begin();
    assert_eq!(w.entities[40].prev.w_axis.x, 1.0, "the way of the last picture is over");
    assert_eq!(moving(&w), [40, 99], "colliders follow in the next picture at the latest");
    w.entities.begin();
    assert_eq!(moving(&w), [0usize; 0]);
}
#[test]
fn what_hangs_on_something_still_is_left_alone() {
    let mut w = world(10);
    let (parent, child) = (w.entities[2].id, w.entities[5].id);
    w.hang_below(child, Some(parent), Place::at(Vec3::Y), AttachTo::Root).unwrap();
    for _ in 0..4 {
        w.entities.begin();
        w.settle();
    }
    assert_eq!((w.entities[5].pos, w.entities.next_touched(0)), (Vec3::Y, None));
    w.entities[2].pos = Vec3::X;
    w.settle();
    assert_eq!(w.entities[5].pos, Vec3::X + Vec3::Y);
    w.entities[2].pos = Vec3::Z;
    (0..3).for_each(|_| w.entities.begin());
    w.settle();
    assert_eq!(w.entities[5].pos, Vec3::Z + Vec3::Y);
}
#[test]
fn kinds_follow_every_change() {
    let mut w = world(50);
    let named = |w: &World| w.entities.places(NAMED).collect::<Vec<_>>();
    assert_eq!(named(&w), [3, 13, 23, 33, 43]);
    w.entities.begin();
    w.entities[7].name = "new".into();
    w.entities[13].name.clear();
    assert_eq!(named(&w), [3, 7, 23, 33, 43], "in the same picture");
    w.entities.begin();
    assert_eq!(named(&w), [3, 7, 23, 33, 43]);
    w.entities.retain(|e| e.name != "n23");
    w.entities.remove(0);
    assert_eq!(named(&w), [2, 6, 31, 41]);
    assert_eq!(w.find("n33"), Some(w.entities[31].id));
}
#[test]
fn a_word_finds_the_same_things_once_it_is_asked_for_often() {
    let mut w = world(80);
    for i in (0..80).step_by(7) {
        w.entities[i].tags = vec!["lamp".into(), format!("t{i}")];
    }
    w.entities[21].name = "village/cart".into();
    w.entities[22].name = "village/cart/seat".into();
    w.entities[24].name = "handcart".into();
    let check = |w: &World| {
        for t in ["lamp", "t14", "n13", "cart", "village/cart", "cart/seat", "none", ""] {
            let below = |e: &Entity| !t.is_empty() && e.name.ends_with(&format!("/{t}"));
            let on = |e: &&Entity| e.name == t || below(e) || e.model == t || e.tags.iter().any(|x| x == t);
            let slow: Vec<u32> = w.entities.iter().filter(on).map(|e| e.id).collect();
            assert_eq!(w.near(Vec3::ZERO, 1.0, Some(t)), slow, "{t}");
            let first = w.entities.iter().find(|e| !t.is_empty() && e.name == t).map(|e| e.id);
            assert_eq!(w.find(t), first, "{t}");
        }
    };
    check(&w);
    assert_eq!(w.near(Vec3::ZERO, 1.0, Some("cart")), [w.entities[21].id]);
    (0..99).for_each(|_| w.entities.asked());
    check(&w);
    (0..2).for_each(|_| w.entities.begin());
    assert!(w.entities.called("none").count() < 10, "most things do not have to be looked at");
    w.entities[8].tags.push("lamp".into());
    w.entities[14].tags.clear();
    check(&w);
    (0..2).for_each(|_| w.entities.begin());
    check(&w);
    w.entities.retain(|e| e.id % 5 != 1);
    w.entities.remove(3);
    w.add("n13", "");
    check(&w);
}
#[test]
fn numbers_lead_to_places() {
    let mut w = world(60);
    let first = w.entities[0].id;
    assert_eq!(w.entities.at(first + 59), Some(59));
    assert_eq!((w.entities.at(first + 60), w.entities.at(first.wrapping_sub(1))), (None, None));
    w.entities.retain(|e| e.id % 7 != 3);
    w.entities.remove(5);
    let new = w.add("", "");
    for (i, e) in w.entities.iter().enumerate() {
        assert_eq!(w.entities.at(e.id), Some(i));
    }
    let gone = (first..new).filter(|id| w.entities.iter().all(|e| e.id != *id));
    assert!(gone.count() > 8 && (first..new).all(|id| w.get(id).is_none_or(|e| e.id == id)));
    let runs = w.entities.runs();
    assert_eq!(runs.iter().map(|r| (r.1 - r.0) as usize).sum::<usize>(), w.entities.len());
}
#[test]
fn a_world_in_the_editor_comes_to_rest() {
    let mut w = world(20);
    w.breathe(0.1);
    w.entities[4].pos = Vec3::X;
    w.breathe(0.1);
    assert_eq!(w.entities[4].prev.w_axis.x, 1.0);
    w.breathe(0.1);
    assert_eq!(w.entities.next_touched(0), None, "nothing moves, so nothing is looked at");
}
#[test]
fn a_kind_is_found_wherever_it_stands() {
    for n in [1, 31, 32, 33, 64, 70] {
        for at in [0, n / 2, n - 1] {
            let mut w = world(0);
            for _ in 0..n {
                w.add("", "");
            }
            w.entities.begin();
            w.entities.begin();
            w.entities[at].name = "it".into();
            assert_eq!(w.entities.places(NAMED).collect::<Vec<_>>(), [at], "{at} of {n}");
            for from in 0..=n {
                assert_eq!(w.entities.next(from, NAMED), (from <= at).then_some(at));
            }
        }
    }
}
