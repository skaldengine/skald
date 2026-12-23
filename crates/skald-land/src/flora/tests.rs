use super::*;
use crate::land::tests::valley;
use glam::Vec3Swizzles;
use std::collections::HashSet;

const WOOD: &str = r#"
[[plant]]
name = "fir"
models = ["a", "b"]
spacing = 6
share = 0.8
where = { slope = [0, 40] }
collide = 0.3
far = 2000
[[plant]]
name = "fern"
models = ["c"]
spacing = 1
of = "fir"
within = [0.8, 3]
[[plant]]
name = "stone"
models = ["d"]
spacing = 3
shy = { fir = 2 }
[[grass]]
models = ["g"]
ground = ["meadow"]
"#;
fn wood() -> (Land, Flora) {
    let mut l = valley();
    l.desc.biome.push(toml::from_str("file = \"wood\"").unwrap());
    let f = Flora::new(&l, |_| Ok(WOOD.into())).unwrap();
    l.plant(&f);
    (l, f)
}
#[test]
fn a_forest_is_the_same_in_pieces() {
    let (l, f) = wood();
    let none = HashSet::new();
    let (lo, hi) = (Vec2::new(-64.0, -64.0), Vec2::new(64.0, 64.0));
    let all = f.plants(&l, lo, hi, 0.0, &none);
    let mut parts = vec![];
    for k in 0..4 {
        let a = lo + Vec2::new((k % 2) as f32, (k / 2) as f32) * 64.0;
        parts.extend(f.plants(&l, a, a + 64.0, 0.0, &none));
    }
    let ids = |v: &[Plant]| v.iter().map(|p| p.id).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(ids(&all), ids(&parts));
    assert_eq!(ids(&all).len(), all.len());
    let count = |k: u16| all.iter().filter(|p| p.kind == k).count();
    assert!(count(0) > 100 && count(1) > 200 && count(2) > 20, "{} {} {}", count(0), count(1), count(2));
    // Farne stehen bei Fichten, Steine nicht
    let near = |p: &Plant| {
        let own = f.plants(&l, p.pos.xz() - 4.0, p.pos.xz() + 4.0, 1000.0, &none);
        own.iter().map(|o| o.pos.xz().distance(p.pos.xz())).fold(f32::MAX, f32::min)
    };
    assert!(all.iter().filter(|p| p.kind == 1).take(40).all(|p| (0.79..3.01).contains(&near(p))));
    assert!(all.iter().filter(|p| p.kind == 2).take(40).all(|p| near(p) >= 1.99));
}
#[test]
fn plants_can_be_found_and_cut() {
    let (l, f) = wood();
    let (lo, hi) = (Vec2::new(-40.0, -40.0), Vec2::new(40.0, 40.0));
    let all = f.plants(&l, lo, hi, 1000.0, &HashSet::new());
    let one = all[3];
    assert_eq!(f.plant(&l, one.id), Some(one));
    let left = f.plants(&l, lo, hi, 1000.0, &HashSet::from([one.id]));
    assert_eq!(left.len(), all.len() - 1);
}
#[test]
fn nothing_grows_on_the_road_or_in_the_lake() {
    let (l, f) = wood();
    let road = &l.line("road").unwrap().way;
    for s in road.points().step_by(100) {
        let all = f.plants(&l, s.pos.xz() - 8.0, s.pos.xz() + 8.0, 0.0, &HashSet::new());
        assert!(all.iter().all(|p| road.nearest(p.pos.xz()).away > 3.9));
    }
    let lake = &l.lakes[0];
    let all = f.plants(&l, lake.lo, lake.hi, 0.0, &HashSet::new());
    assert!(all.iter().all(|p| l.lake_at(p.pos.xz()).is_none_or(|k| p.pos.y > k.level - 0.1)));
}
#[test]
fn grass_grows_where_it_may() {
    let (l, f) = wood();
    let mut all = vec![];
    for k in 0..64 {
        let lo = Vec2::new((k % 8) as f32, (k / 8) as f32) * 16.0 - 64.0;
        let g = f.grass(&l, 0, lo, 16.0);
        assert!(g.iter().all(|p| p.pos.xz().cmpge(lo - 1.0).all() && p.pos.xz().cmple(lo + 17.0).all()));
        all.extend(g);
    }
    assert!(all.len() > 20_000, "{}", all.len());
    for p in all.iter().step_by(97) {
        assert!((l.height(p.pos.xz(), 0.25, crate::Use::Walk) - p.pos.y).abs() < 0.25);
        assert_ne!(l.kind_at(p.pos.xz()), "road");
        assert!(l.water(p.pos.xz()).is_none_or(|w| w < p.pos.y + 0.1));
    }
}
