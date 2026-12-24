//! Zielen, anstoßen, fließen, Wege suchen.
use super::{FLAT, cell, stand};
use crate::{
    AIR, Stand,
    play::{BOX, Flow, Gait, hulls, ray, way},
};
use glam::{IVec3, Vec3};

#[test]
fn rays_stop_at_the_first_block() {
    let s = stand(FLAT);
    let hit = ray(&s, Vec3::new(3.5, 40.0, 3.5), Vec3::NEG_Y, 20.0, |k| k.solid).unwrap();
    assert_eq!((hit.at, hit.before, hit.normal), (IVec3::new(3, 32, 3), IVec3::new(3, 33, 3), Vec3::Y));
    assert!((hit.dist - 7.0).abs() < 1e-3);
    assert!(ray(&s, Vec3::new(3.5, 40.0, 3.5), Vec3::NEG_Y, 5.0, |k| k.solid).is_none());
    // Genau auf einer Kante: Es zählt die Zelle, in der der Anfang liegt
    let hit = ray(&s, Vec3::new(3.0, 40.0, -2.0), Vec3::NEG_Y, 20.0, |k| k.solid).unwrap();
    assert_eq!(hit.at, IVec3::new(3, 32, -2));
    let slant = Vec3::new(1.0, -1.0, 0.5).normalize();
    let hit = ray(&s, Vec3::new(-7.2, 36.3, 100.1), slant, 50.0, |k| k.solid).unwrap();
    let at = Vec3::new(-7.2, 36.3, 100.1) + slant * hit.dist;
    assert!((at.y - 33.0).abs() < 1e-3 && hit.at.y == 32, "{at}");
}
#[test]
fn ground_is_one_box() {
    let s = stand(FLAT);
    let all = hulls(&s.near(), IVec3::new(0, 32 / BOX, 0));
    assert_eq!(all.len(), 1);
    assert_eq!((all[0].lo, all[0].hi), (Vec3::new(0.0, 32.0, 0.0), Vec3::new(8.0, 33.0, 8.0)));
    assert!(hulls(&s.near(), IVec3::new(0, 1, 0)).is_empty(), "nobody gets down there");
}
fn run(s: &Stand, f: &mut Flow) {
    for _ in 0..200 {
        f.step(s, 0.2);
        if f.is_still() {
            return;
        }
    }
    panic!("it never comes to rest");
}
#[test]
fn water_runs_and_dries_up() {
    let s = stand(FLAT);
    let water = cell(&s, "water");
    let p = IVec3::new(0, 36, 0);
    let mut f = Flow::default();
    s.set(p, water).unwrap();
    f.touch(p);
    run(&s, &mut f);
    let at = |x: i32, y: i32| s.maker.stock.is_liquid(s.get(IVec3::new(x, y, 0)));
    assert!(at(0, 33) && at(7, 33) && !at(8, 33) && !at(1, 34), "it falls and spreads seven blocks");
    s.set(p, AIR).unwrap();
    f.touch(p);
    run(&s, &mut f);
    assert!(!at(0, 33) && !at(5, 33) && s.edits().is_empty(), "without a source everything is gone");
}
#[test]
fn sand_falls_and_reeds_break() {
    let s = stand(FLAT);
    let (sand, reed) = (cell(&s, "sand"), cell(&s, "reed"));
    let mut f = Flow::default();
    for (p, c) in [(IVec3::new(4, 40, 4), sand), (IVec3::new(9, 33, 9), reed)] {
        s.set(p, c).unwrap();
        f.touch(p);
    }
    run(&s, &mut f);
    assert_eq!((s.get(IVec3::new(4, 33, 4)), s.get(IVec3::new(9, 33, 9))), (sand, reed));
    s.set(IVec3::new(9, 32, 9), AIR);
    f.touch(IVec3::new(9, 32, 9));
    run(&s, &mut f);
    assert_eq!(s.get(IVec3::new(9, 33, 9)), AIR);
}
#[test]
fn a_way_leads_around_a_wall_and_up_a_step() {
    let s = stand(FLAT);
    let stone = cell(&s, "stone");
    for z in -4..=4 {
        for y in 33..36 {
            s.set(IVec3::new(5, y, z), stone);
        }
    }
    s.set(IVec3::new(9, 33, 0), stone);
    let w = way(&s, IVec3::new(0, 33, 0), IVec3::new(9, 34, 0), Gait::default(), 4000);
    assert_eq!(w.last(), Some(&IVec3::new(9, 34, 0)));
    assert!(w.iter().all(|p| p.x != 5 || p.z.abs() > 4), "{w:?}");
    let far = way(&s, IVec3::new(0, 33, 0), IVec3::new(0, 60, 9), Gait::default(), 500);
    assert!(far.last().is_some_and(|p| p.z >= 8), "as near as possible: {far:?}");
}
