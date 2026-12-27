use super::*;
use skald_render::GATE;
use std::sync::{Mutex, MutexGuard, PoisonError};

static ONE: Mutex<()> = Mutex::new(());

fn alone() -> MutexGuard<'static, ()> {
    ONE.lock().unwrap_or_else(PoisonError::into_inner)
}
fn closed() -> MutexGuard<'static, ()> {
    GATE.lock().unwrap_or_else(PoisonError::into_inner)
}
fn begun(p: &Place) -> Engine {
    let a = Assets::open(&p.root(), "t").unwrap();
    let mut ahead = Ahead::new(&p.root(), "t", None, Some(a)).unwrap();
    ahead.beside = true;
    let mut e = p.with(ahead);
    e.gently();
    e.play_for_someone();
    e
}
fn coming(e: &mut Engine) {
    let end = Instant::now() + Duration::from_secs(60);
    while e.r.is_coming() {
        assert!(Instant::now() < end, "the 3D side never comes");
        frame(e);
    }
}

#[test]
fn the_menu_begins_while_the_3d_side_is_prepared() {
    let _one = alone();
    let p = Place::new("beside");
    let gate = closed();
    let mut e = begun(&p);
    frame(&mut e);
    assert!(e.r.is_coming() && !e.r.is_3d() && !e.prepares());
    leave(&mut e, "ring");
    (0..5).for_each(|_| frame(&mut e));
    assert!(e.is_waiting() && e.prepares() && !e.r.is_3d(), "the page stays until everything is there");
    drop(gate);
    arrive(&mut e, frame);
    assert!(e.r.is_3d() && !e.prepares() && e.applied.side);
    frame(&mut e);
    assert!(e.flat.is_none());
    let late: Vec<_> = e.r.pipelines.late().collect();
    assert!(late.is_empty(), "{late:?} should have been prepared beside the menu");
    leave(&mut e, "menu");
    frame(&mut e);
    frame(&mut e);
    assert!(e.flat.is_some(), "the flat side still has its programs");
}
#[test]
fn a_player_who_stays_in_the_menu_never_waits() {
    let _one = alone();
    let p = Place::new("patient");
    let gate = closed();
    let mut e = begun(&p);
    e.choose(&["graphics.upscale_mode=performance".into()]).unwrap();
    frame(&mut e);
    drop(gate);
    coming(&mut e);
    assert!(e.r.is_3d() && e.game.world.borrow().is_flat());
    assert!(e.r.pipelines.has_beside(), "what a lower quality needs is made in the menu too");
    let end = Instant::now() + Duration::from_secs(60);
    while e.r.pipelines.has_beside() {
        assert!(Instant::now() < end, "what a lower quality needs is never ready");
        frame(&mut e);
    }
    leave(&mut e, "page");
    frame(&mut e);
    leave(&mut e, "room");
    assert!(!e.prepares());
    arrive(&mut e, frame);
    let mut there = p.engine(Some("room"));
    there.play_for_someone();
    there.choose(&["graphics.upscale_mode=performance".into()]).unwrap();
    assert_eq!(e.r.quality.scale, there.r.quality.scale);
}
#[test]
fn a_game_that_ends_does_not_wait_for_the_3d_side() {
    let _one = alone();
    let p = Place::new("ends");
    let gate = closed();
    let mut e = begun(&p);
    frame(&mut e);
    drop(e);
    drop(gate);
}
#[test]
fn whoever_cannot_show_a_page_waits_at_once() {
    let _one = alone();
    let p = Place::new("at-once");
    let gate = closed();
    let mut e = begun(&p);
    e.gentle(false);
    frame(&mut e);
    drop(gate);
    leave(&mut e, "room");
    assert!(!e.is_waiting() && e.r.is_3d());
    frame(&mut e);
}
