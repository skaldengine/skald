use super::*;
use glam::Quat;
fn seeds(n: usize) -> Vec<Seed> {
    (0..n).map(|i| Seed::new(Vec3::X * i as f32, Quat::IDENTITY, 1.0, 0, 0.5)).collect()
}
#[test]
fn places_are_used_again() {
    let mut s = Soil::default();
    s.resize([Some(1.0)].into_iter());
    s.put(1, seeds(130), true, false);
    s.put(2, seeds(10), false, false);
    assert_eq!((s.top, s.count()), (4, 140));
    s.take(1);
    assert_eq!(s.open.values().filter(|o| o.is_none()).count(), 3);
    s.put(3, seeds(100), true, false);
    assert_eq!((s.top, s.free.len()), (4, 1));
    assert_eq!(s.open.values().filter(|o| o.is_some()).count(), 3);
}
#[test]
fn only_what_stands_here_is_counted() {
    let mut s = Soil::default();
    s.resize([Some(1.0); 3].into_iter());
    let of = |kind: u16, n: usize| seeds(n).into_iter().map(move |s| Seed { kind, ..s });
    s.put(1, of(2, 30).chain(of(0, 5)).chain(of(2, 4)).collect(), true, false);
    s.put(2, of(2, 6).collect(), true, false);
    assert_eq!(s.standing(3), [5, 0, 40]);
    s.take(1);
    assert_eq!(s.standing(3), [0, 0, 6]);
}
#[test]
fn a_model_that_arrives_moves_only_the_balls() {
    let mut s = Soil::default();
    s.resize([None].into_iter());
    s.put(1, seeds(100), true, false);
    s.open.clear();
    s.put(2, seeds(10), true, false);
    let old = s.beds[&1].balls[0][3];
    s.resize([Some(UNKNOWN * 2.0)].into_iter());
    assert!(s.round && s.open.len() == 1, "only the new piece is still on its way");
    let all = s.rounds();
    assert!(all[0][3] > old && all[1][3] > 0.0);
    assert_eq!(all[2], NOTHING);
}
#[test]
fn a_felled_tree_leaves_and_comes_back() {
    let mut s = Soil::default();
    s.resize([None].into_iter());
    s.put(1, seeds(100), true, false);
    s.open.clear();
    let old = s.beds[&1].version;
    s.weed(1, |s| s.pos[0] != 70.0);
    assert_eq!(s.beds[&1].seeds[70].scale, -1.0);
    assert!(s.open.len() == 1 && s.beds[&1].version > old);
    s.weed(1, |_| true);
    assert_eq!(s.beds[&1].seeds[70].scale, 1.0);
}
#[test]
fn a_house_hides_only_what_is_under_it() {
    let mut s = Soil::default();
    s.resize([None].into_iter());
    s.put(1, seeds(200), true, false);
    s.open.clear();
    let beside = |s: &Seed| !(70.0..80.0).contains(&s.pos[0]);
    s.weed(1, beside);
    assert_eq!(s.beds[&1].seeds.iter().filter(|s| s.scale < 0.0).count(), 10);
    assert_eq!(s.open.len(), 1, "the other blocks stay as they are");
    let old = s.beds[&1].version;
    s.weed(1, beside);
    assert_eq!(s.beds[&1].version, old, "nothing changed");
    s.weed(1, |_| true);
    assert!(s.beds[&1].seeds.iter().all(|s| s.scale == 1.0));
}
#[test]
fn a_block_knows_how_far_it_is_seen() {
    let sort = |far: f32, grass: bool| Sort {
        model: "fir".into(),
        far,
        detail: 1.0,
        wind: true,
        rt: true,
        rt_detail: 1.0,
        grass,
        reach: 1.0,
    };
    let one = |kind: usize| Seed::new(Vec3::ZERO, Quat::IDENTITY, 1.0, kind, 0.5);
    let s = Soil::new(&[sort(60.0, true), sort(300.0, false), sort(90.0, false)]);
    assert_eq!(s.far(&[one(0), one(0)]), -60.0);
    assert_eq!(s.far(&[one(2), one(1), one(2)]), 300.0);
    assert!(Soil::default().far(&[one(1)]) > 1e9);
}
#[test]
fn a_late_piece_grows_before_rays_see_it() {
    let mut s = Soil::default();
    s.resize([Some(1.0)].into_iter());
    s.put(1, seeds(10), true, false);
    let old = s.age();
    s.put(2, seeds(10), true, true);
    assert!(s.beds[&1].ripe && !s.beds[&2].ripe && s.age() == old);
    s.grow(0.3);
    assert!(!s.beds[&2].ripe);
    s.grow(0.4);
    assert!(s.beds[&2].ripe && s.age() > old && s.young.is_empty());
    s.put(3, seeds(10), true, true);
    s.take(3);
    s.put(4, seeds(10), true, true);
    s.grow(1.0);
    assert!(s.beds[&4].ripe && s.blocks() == 3);
}
