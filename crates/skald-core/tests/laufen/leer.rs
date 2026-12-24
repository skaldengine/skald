//! Auch wer durch Körper hindurchgeht, steht auf dem, was unter seinen Füßen liegt: ein Toter auf einer Brücke oder in
//! einer Welt ohne Gelände.
use super::{
    hilfe::{Lauf, quader},
    near,
};
use skald_core::assets::Height;
use std::sync::Arc;

/// Eine Platte bis z = −6 mit einer Wand bei z = −2, sonst nichts
fn void(name: &str, y: f32) -> Lauf {
    let l = Lauf::new(
        name,
        [0.0, y, 0.0],
        &[quader([0.0, -0.25, -2.0], [4.0, 0.25, 4.0]), quader([0.0, 1.5, -2.0], [4.0, 1.5, 0.1])],
    );
    l.g.world.borrow_mut().height = Some(Arc::new(Height::none()));
    l
}

#[test]
fn the_dead_stay_on_the_floor_of_a_world_without_terrain() {
    let mut l = void("tot_steht", 0.0);
    l.walk(0.0, 0.0, 0.2);
    l.eval("held.solid = false");
    let b = l.walk(0.0, 0.0, 1.5);
    assert!(near(b.pos.y, 0.0) && b.grounded, "{b:?}");
    // Durch die Wand geht er noch immer, und hinter der Kante trägt nichts mehr
    let b = l.walk(0.0, -2.0, 1.8);
    assert!(near(b.pos.y, 0.0) && b.pos.z < -3.0, "{b:?}");
    let b = l.walk(0.0, -2.0, 2.5);
    assert!(b.pos.y < -2.0 && !b.grounded, "{b:?}");
}

#[test]
fn whoever_dies_in_the_air_lands() {
    let mut l = void("tot_faellt", 3.0);
    l.eval("held.solid = false");
    let b = l.walk(0.0, 0.0, 1.5);
    assert!(near(b.pos.y, 0.0) && b.grounded, "{b:?}");
}

#[test]
fn a_bridge_carries_the_dead_unless_they_shall_sink() {
    let mut l = Lauf::new("tot_bruecke", [0.0, 2.0, 0.0], &[quader([0.0, 1.9, 0.0], [2.0, 0.1, 2.0])]);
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
    // Ein Baumstamm, über den jeder steigen könnte
    let mut l = Lauf::new("tot_stamm", [0.0, 0.0, 0.0], &[quader([0.0, 0.12, -2.0], [2.0, 0.12, 0.3])]);
    l.walk(0.0, 0.0, 0.2);
    l.eval("held.solid = false");
    l.walk(0.0, -2.0, 2.0);
    assert!(l.film.iter().all(|b| near(b.pos.y, 0.0)));
}
