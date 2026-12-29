use super::*;
use crate::{LandDesc, Sources, mask::Setting, noise::smooth};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

fn land(volume: &str) -> Land {
    let t = format!(
        "size = 256\ngrid = 2\nbase = 20\n[[layer]]\nkind = \"peak\"\nat = [0, 0]\nradius = 90\nheight = 40\n{volume}"
    );
    let d = LandDesc::parse(&[("a".into(), t)]).unwrap();
    Land::new(d, &Sources { read: &|_| anyhow::bail!("none"), keep: None }).unwrap()
}
#[test]
fn a_cave_opens_the_hill() {
    let l = land("[[volume]]\nkind = \"cave\"\nrough = 0.2\nrows = \"\"\"\n0 24 80 3\n0 25 40 4\n0 25 10 5\n\"\"\"");
    let v = &l.volumes[0];
    let s = &l.shells()[0];
    assert!(s.points.len() > 500, "{}", s.points.len());
    let under = s.points.iter().any(|p| p.xz().distance(Vec2::new(0.0, 12.0)) < 1.0 && p.y < 24.0);
    let above = s.points.iter().any(|p| p.xz().distance(Vec2::new(0.0, 12.0)) < 1.0 && p.y > 26.0);
    assert!(under && above);
    let floor = l.den(Vec2::new(0.0, 12.0)).unwrap();
    assert!((v.room(Vec2::new(0.0, 12.0)).unwrap()[0] - floor).abs() < 0.1 && l.den(Vec2::new(30.0, 12.0)).is_none());
    assert!((50..90).any(|z| l.open(Vec2::new(0.0, z as f32))));
    assert!(!l.open(Vec2::new(0.0, 10.0)) && !l.open(Vec2::new(40.0, 60.0)));
    let wrong = |t: &&[u32; 3]| {
        let [a, b, c] = t.map(|i| s.points[i as usize]);
        let n = (b - a).cross(c - a);
        n.length() > 1e-6 && n.normalize().dot(s.normals[t[0] as usize]) < -0.2
    };
    assert!(s.tris.iter().filter(wrong).count() * 200 < s.tris.len());
}
#[test]
fn an_arch_stands_above_the_ground() {
    let l = land("[[volume]]\nkind = \"arch\"\nrows = \"\"\"\n60 18 -60 3\n70 34 -66 2.5\n80 18 -72 3\n\"\"\"");
    let s = &l.shells()[0];
    assert!(s.points.iter().any(|p| p.y > 34.0));
    assert!(!l.open(Vec2::new(70.0, -66.0)));
}
fn cave(cell: f32, rows: &str) -> String {
    format!("[[volume]]\nkind = \"cave\"\nrough = 0\nsoft = 0.6\ncell = {cell}\nrows = \"\"\"\n{rows}\n\"\"\"\n")
}
fn spots(s: &Shell) -> impl Iterator<Item = [[u32; 3]; 3]> + '_ {
    s.tris.iter().map(move |t| t.map(|i| s.points[i as usize].to_array().map(f32::to_bits)))
}
#[test]
fn caves_that_cross_are_one_space_without_a_gap() {
    for (one, two) in [(0.5, 0.5), (0.5, 2.0), (4.0, 1.0)] {
        let l = land(&(cave(one, "-40 -20 0 4\n40 -20 0 4") + &cave(two, "0 -20 -40 4\n0 -20 40 4")));
        let s = l.shells();
        assert!(s.iter().all(|s| s.tris.len() > 40), "{one} {two}: each cave keeps walls of its own");
        let deep = |p: &Vec3| l.volumes.iter().map(|v| v.tube(*p)).fold(f32::MAX, f32::min);
        let most = s.iter().flat_map(|s| &s.points).map(deep).fold(f32::MAX, f32::min);
        assert!(most > -0.4 * one.max(two).max(1.0), "{one} {two}: rock stands {most} m deep in the way");
        let mut edges = std::collections::HashMap::new();
        for [a, b, c] in s.iter().flat_map(spots) {
            for (x, y) in [(a, b), (b, c), (c, a)] {
                *edges.entry((x.min(y), x.max(y))).or_insert(0) += if x < y { 1 } else { -1 };
            }
        }
        let open = edges.values().filter(|n| **n != 0).count();
        assert_eq!(open, 0, "{one} {two}: the walls do not meet");
    }
}
#[test]
fn caves_share_a_mouth_and_leave_others_alone() {
    let l = land(
        &(cave(0.5, "0 24 80 3\n0 25 10 3")
            + &cave(0.5, "2 24 80 3\n40 25 20 3")
            + &cave(0.5, "-40 -20 -20 3\n-10 -20 -20 3")),
    );
    assert_eq!(l.volumes.iter().map(|v| v.with.len()).collect::<Vec<_>>(), [2, 2, 1]);
    let s = l.shells();
    let mut seen = std::collections::HashSet::new();
    for mut t in s.iter().flat_map(spots) {
        t.sort();
        assert!(seen.insert(t), "the ground at the mouth lies there twice");
    }
    let deep = |p: &&Vec3| l.volumes.iter().any(|v| v.tube(**p) < -0.4);
    assert_eq!(s.iter().flat_map(|s| &s.points).filter(deep).count(), 0);
}
#[test]
fn things_in_two_caves_lie_on_the_lower_floor() {
    let l = land(&(cave(0.5, "-40 -18 0 4\n40 -18 0 4") + &cave(0.5, "0 -20 -40 4\n0 -20 40 4")));
    let floor = |x: f32, z: f32| l.den(Vec2::new(x, z)).unwrap();
    assert!((floor(20.0, 0.0) + 20.4).abs() < 0.15, "{}", floor(20.0, 0.0));
    assert!((floor(0.0, 0.0) + 22.4).abs() < 0.15, "{}", floor(0.0, 0.0));
}
#[test]
fn a_wall_is_moist_beside_the_mouth_and_not_high_above_it() {
    let wall =
        "size = 256\ngrid = 2\nbase = 20\n[[layer]]\nkind = \"plateau\"\nat = [0, 0]\nradius = 100\nheight = 60\n";
    let t = format!("{wall}soft = 8\n{}", cave(0.5, "-120 22.4 0 4\n0 22.4 0 4"));
    let d = LandDesc::parse(&[("a".into(), t)]).unwrap();
    let l = Land::new(d, &Sources { read: &|_| anyhow::bail!("none"), keep: None }).unwrap();
    let set = Setting { maps: None, ..l.setting() };
    let at = |x: f32| {
        let p = Vec2::new(x, 0.0);
        let h = l.height(p, 0.5, Use::Walk);
        (h, l.volumes[0].away(p), set.facts_on(p, h, Vec2::ZERO).moist)
    };
    let (foot, high) = (at(-109.5), at(-103.5));
    assert!(foot.0 < 21.0 && foot.1 < 4.0 && foot.2 > 0.7, "in front of the mouth: {foot:?}");
    assert!(high.0 > 40.0 && high.1 < 4.0 && high.2 == 0.4, "high above the mouth: {high:?}");
}
#[test]
fn a_long_cave_is_open_where_a_steep_slope_begins() {
    let asked = AtomicUsize::new(0);
    let slope = |p: Vec2| 20.0 + 40.0 * smooth(0.0, 8.0, 900.0 - p.length());
    for rows in ["-1000 40 0 4\n1000 40 0 4", "-720 40 -720 4\n0 40 0 4\n720 40 720 4"] {
        asked.store(0, Relaxed);
        let ground = |p: Vec2| {
            asked.fetch_add(1, Relaxed);
            slope(p)
        };
        let d = LandDesc::parse(&[("a".into(), format!("size = 2560\n{}", cave(1.0, rows)))]).unwrap();
        let v = Volume::new(&d.volume[0], 1, ground).unwrap();
        let end = Vec2::new(v.points[0][0], v.points[0][2]).normalize();
        for way in [end, -end] {
            let spots = (0..120 * 90).map(|k| (890.0 + (k % 120) as f32 * 0.1, (k / 120) as f32 * 0.1 - 4.5));
            let open = spots.map(|(far, side)| way * far + way.perp() * side);
            let open: Vec<Vec2> = open.filter(|p| v.opens(p.extend(slope(*p)).xzy())).collect();
            assert!(open.len() > 200, "{}", open.len());
            let most = open.iter().map(|p| v.away(*p)).fold(0.0, f32::max);
            assert!(most < 1.3, "{rows}: ground stays in the way {most} m from the opening that is known");
        }
        assert!(v.away(Vec2::ZERO) > 1e6, "far inside no opening is near");
        let asked = asked.load(Relaxed);
        assert!(asked < 600_000, "{rows}: {asked} heights for one cave are too many");
    }
}
