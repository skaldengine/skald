use super::{
    near,
    support::{Run, block},
};
use skald_core::assets::Height;
use std::sync::Arc;

fn void(name: &str, y: f32) -> Run {
    let l = Run::new(
        name,
        [0.0, y, 0.0],
        &[block([0.0, -0.25, -2.0], [4.0, 0.25, 4.0]), block([0.0, 1.5, -2.0], [4.0, 1.5, 0.1])],
    );
    l.g.world.borrow_mut().height = Some(Arc::new(Height::none()));
    l
}

#[test]
fn the_dead_stay_on_the_floor_of_a_world_without_terrain() {
    let mut l = void("dead_stands", 0.0);
    l.walk(0.0, 0.0, 0.2);
    l.eval("held.solid = false");
    let b = l.walk(0.0, 0.0, 1.5);
    assert!(near(b.pos.y, 0.0) && b.grounded, "{b:?}");
    let b = l.walk(0.0, -2.0, 1.8);
    assert!(near(b.pos.y, 0.0) && b.pos.z < -3.0, "{b:?}");
    let b = l.walk(0.0, -2.0, 2.5);
    assert!(b.pos.y < -2.0 && !b.grounded, "{b:?}");
}

#[test]
fn whoever_dies_in_the_air_lands() {
    let mut l = void("dead_falls", 3.0);
    l.eval("held.solid = false");
    let b = l.walk(0.0, 0.0, 1.5);
    assert!(near(b.pos.y, 0.0) && b.grounded, "{b:?}");
}

#[test]
fn a_bridge_carries_the_dead_unless_they_shall_sink() {
    let mut l = Run::new("dead_bridge", [0.0, 2.0, 0.0], &[block([0.0, 1.9, 0.0], [2.0, 0.1, 2.0])]);
    l.walk(0.0, 0.0, 0.2);
    l.eval("held.solid = false");
    let b = l.walk(0.0, 0.0, 1.0);
    assert!(near(b.pos.y, 2.0) && b.grounded, "{b:?}");
    l.eval("held.sinks = true");
    let b = l.walk(0.0, 0.0, 1.0);
    assert!(near(b.pos.y, 0.0) && b.grounded, "{b:?}");
}

#[test]
fn nobody_climbs_what_he_passes_through() {
    let mut l = Run::new("dead_trunk", [0.0, 0.0, 0.0], &[block([0.0, 0.12, -2.0], [2.0, 0.12, 0.3])]);
    l.walk(0.0, 0.0, 0.2);
    l.eval("held.solid = false");
    l.walk(0.0, -2.0, 2.0);
    assert!(l.film.iter().all(|b| near(b.pos.y, 0.0)));
}
