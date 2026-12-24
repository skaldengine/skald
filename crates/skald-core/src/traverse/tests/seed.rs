//! Der Stand beim Server als ein paar Zahlen: Wer ihn annimmt, macht dort weiter, auch wenn er hier gerade losließ.
use super::{
    super::{Seed, Travel},
    Probe,
};
use crate::world::World;
use glam::Vec3;
use skald_render::{WaterDesc, WaterSet};
use std::sync::Arc;

fn travel(w: &World, id: u32) -> &Travel {
    w.get(id).unwrap().char.as_ref().unwrap().travel.as_ref().unwrap()
}
/// Loslassen und den Stand von eben wieder annehmen. Zurück kommt er selbst und was daraus wurde
fn again(p: &Probe) -> [Seed; 2] {
    let mut w = p.l.g.world.borrow_mut();
    let id = w.find("held").unwrap();
    let was = travel(&w, id).seed();
    assert!(was.tag != 0 && was.tag < Seed::TAGS && was.at.len() <= Seed::MOST, "{was:?}");
    w.get_mut(id).unwrap().char.as_mut().unwrap().travel.as_mut().unwrap().release();
    assert!(!travel(&w, id).attached());
    w.resume(id, Some(&was));
    let now = travel(&w, id).seed();
    assert_eq!((was.tag, was.on, was.at.len()), (now.tag, now.on, now.at.len()));
    [was, now]
}
fn same(p: &Probe) {
    let [was, now] = again(p);
    assert!(was.at.iter().zip(&now.at).all(|(a, b)| (a - b).abs() < 1e-3), "{was:?} {now:?}");
}

#[test]
fn a_climber_goes_on_where_the_server_has_him() {
    let mark = "for _, e in world:all() do if e.pos.y > 1.9 then e.climb = true end end";
    let mut p = Probe::new("stand_wand", &[([0.0, 3.0, 4.0], [3.0, 3.0, 1.0])], mark);
    p.until(3.0, "y = 1,", "", "climb");
    let low = p.run(0.8, "y = 1,", "");
    same(&p);
    let high = p.run(1.0, "y = 1,", "");
    assert!(p.seen.last().is_some_and(|m| m == "climb") && high.y > low.y + 0.2, "{low} {high} {:?}", p.seen);
}
#[test]
fn whoever_hangs_on_an_edge_or_pulls_up_goes_on_there() {
    let mut p = Probe::new("stand_kante", &[([0.0, 1.45, 5.0], [1.2, 1.45, 1.2])], "");
    p.run(0.55, "y = 1,", "");
    let at = p.until(2.0, "", "jump = true,", "hang");
    p.run(0.4, "", "");
    same(&p);
    let still = p.run(0.3, "", "");
    assert!((still.y - at.y).abs() < 0.3 && p.seen.last().is_some_and(|m| m == "hang"), "{at} {still} {:?}", p.seen);
    p.until(2.0, "y = 1,", "", "climb_up");
    again(&p);
    let up = p.until(2.4, "y = 1,", "", "foot");
    assert!((up.y - 2.9).abs() < 0.03, "{up} {:?}", p.seen);
}
#[test]
fn a_swimmer_goes_on_where_the_server_has_him() {
    let mut p = Probe::new("stand_becken", &[], "");
    let lake = WaterDesc { pos: Vec3::new(0.0, 2.7, 0.0), size: [60.0, 60.0], ..Default::default() };
    p.l.g.world.borrow_mut().water = Arc::new(WaterSet::new(&[lake]));
    p.until(1.0, "", "", "dive");
    same(&p);
    p.until(4.0, "rise = true,", "", "swim");
    let from = p.run(0.6, "y = 1,", "");
    same(&p);
    let to = p.run(0.6, "y = 1,", "");
    assert!(to.z < from.z - 0.2 && p.seen.last().is_some_and(|m| m == "swim"), "{from} {to} {:?}", p.seen);
}
