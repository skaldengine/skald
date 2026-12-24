//! Kleine Welten aus Quadern: Kommt man hinüber, hinauf, darunter durch, und ist alles dicht?
use super::*;
use crate::{Filter, Mesh, NONE, Path, Scratch, Spot, tile::GATE};
use std::sync::Arc;

fn cube(low: [f32; 3], high: [f32; 3]) -> Shape {
    let p = |k: usize| {
        let pick = |a: usize| if k >> a & 1 == 1 { high[a] } else { low[a] };
        Vec3::new(pick(0), pick(1), pick(2))
    };
    let f = [[0, 4, 6, 2], [1, 3, 7, 5], [0, 1, 5, 4], [2, 6, 7, 3], [0, 2, 3, 1], [4, 5, 7, 6]];
    Shape { tris: f.iter().flat_map(|q| [[p(q[0]), p(q[1]), p(q[2])], [p(q[0]), p(q[2]), p(q[3])]]).collect() }
}
fn world(shapes: &[Shape], b: &Body) -> Mesh {
    marked(shapes, b, &[])
}
fn marked(shapes: &[Shape], b: &Body, marks: &[Mark]) -> Mesh {
    let r = Raster::default();
    let land = |_, _| Some((0.0, 1.0));
    let site = Site { shapes, land: &land, hollow: &|_| false, water: &|_, _| None, marks };
    let mut m = Mesh::new(r, (-2, -2), (4, 4));
    let all = (-2..2).flat_map(|x| (-2..2).map(move |z| (x, z)));
    m.set(all.map(|t| Arc::new(build(&site, b, &r, t))).collect());
    m
}
fn spot(m: &Mesh, x: f32, y: f32, z: f32) -> Spot {
    m.nearest(Vec3::new(x, y, z), 0.6, 0.7).unwrap_or_else(|| panic!("nothing at {x} {y} {z}"))
}
fn way(m: &Mesh, a: Spot, b: Spot) -> Path {
    m.path(&mut Scratch::default(), a, b, &Filter::default()).unwrap()
}
/// Jede Kante hat einen Nachbarn, der sie auch kennt, und alle Vielecke sind konvex
fn sound(m: &Mesh) {
    for t in (0..m.slots.len()).filter_map(|s| m.tile(s)) {
        for (p, k, n) in t.edges() {
            let (a, b) = t.edge(&t.polys[p as usize], k);
            assert!(a != b);
            if n < GATE {
                let back = t.edges().any(|(q, j, o)| q == n && o == p && t.edge(&t.polys[q as usize], j) == (b, a));
                assert!(back, "edge {a} {b} of {p} has no way back in {:?}", t.at);
            }
        }
        for p in &t.polys {
            for k in 0..p.n as usize {
                let (a, b) = t.edge(p, k);
                assert!(crate::side(a, b, t.corner(p, k + 2)) > -1e-3, "not convex in {:?}", t.at);
            }
        }
    }
}
#[test]
fn open_ground() {
    let m = world(&[], &Body::default());
    sound(&m);
    assert!(m.polys <= 16 * 2, "{} polygons for an empty plane", m.polys);
    let (a, b) = (spot(&m, -30.0, 0.0, -29.0), spot(&m, 30.0, 0.0, 28.0));
    let p = way(&m, a, b);
    assert!(p.whole);
    let c = m.corners(&p, 0, a.at, 9, true);
    assert_eq!(c.len(), 1, "a straight way has no corners: {c:?}");
    assert!(m.ray(a, b.at).wall.is_none());
}
#[test]
fn around_a_wall() {
    let m = world(&[cube([-10.0, 0.0, -0.5], [10.0, 3.0, 0.5])], &Body::default());
    sound(&m);
    let (a, b) = (spot(&m, 0.0, 0.0, -3.0), spot(&m, 0.0, 0.0, 3.0));
    let p = way(&m, a, b);
    let far = m.length(&p, a.at);
    let best = 2.0 * (10.35f32.powi(2) + 2.15f32.powi(2)).sqrt() + 1.7;
    assert!(p.whole && far > best - 0.7 && far < best + 0.8, "{far} instead of {best}");
    let r = m.ray(a, b.at);
    assert!(r.wall.is_some() && (r.at.at.z + 0.85).abs() < 0.25, "{:?}", r.at);
    let s = m.slide(a, Vec3::new(4.0, 0.0, 3.0));
    assert!(s.at.x > 3.5 && s.at.z < -0.6, "{:?}", s.at);
    let mut w = vec![];
    m.walls(spot(&m, 0.0, 0.0, -1.0), 1.0, &mut w);
    assert!(!w.is_empty());
}
#[test]
fn a_locked_door_is_a_wall_until_it_is_gone() {
    let wall = [cube([-32.0, 0.0, -0.2], [3.0, 3.0, 0.2]), cube([5.0, 0.0, -0.2], [32.0, 3.0, 0.2])];
    let ring = [[3.0, -0.6], [5.0, -0.6], [5.0, 0.6], [3.0, 0.6]].map(Vec2::from).to_vec();
    let m = marked(&wall, &Body::default(), &[Mark { area: crate::DOOR, ring, low: -1.0, high: 3.0 }]);
    let (a, b) = (spot(&m, 4.0, 0.0, -3.0), spot(&m, 4.0, 0.0, 3.0));
    let through = |f: &Filter| {
        let line = m.ray_over(a, b.at, |p| f.per_metre(m.area(p)).is_some()).wall.is_none();
        assert_eq!(m.path(&mut Scratch::default(), a, b, f).unwrap().whole, line);
        line
    };
    assert!(m.ray(a, b.at).wall.is_none());
    assert!(through(&Filter::default()));
    assert!(!through(&Filter { shut: &[true], ..Default::default() }));
    assert!(through(&Filter { shut: &[true], gone: &[true], ..Default::default() }));
}
#[test]
fn bridge_and_below() {
    // Rampe aus Stufen auf eine Brücke, darunter führt ein Weg hindurch
    let stair = |i: usize| {
        let x = -10.0 + i as f32 * 0.5;
        cube([x, 0.0, -1.5], [x + 0.5, 0.3 * (i + 1) as f32, 1.5])
    };
    let mut s: Vec<Shape> = (0..10).map(stair).collect();
    s.push(cube([-5.0, 2.7, -1.5], [6.0, 3.0, 1.5]));
    let m = world(&s, &Body::default());
    sound(&m);
    let (below, above) = (spot(&m, 0.0, 0.0, 0.0), spot(&m, 0.0, 3.0, 0.0));
    assert!(below.poly != above.poly && (above.at.y - 3.0).abs() < 0.05 && below.at.y.abs() < 0.05);
    let p = way(&m, below, above);
    assert!(p.whole, "{p:?}");
    let far = m.length(&p, below.at);
    assert!(far > 19.0 && far < 24.0, "{far} {:?}", m.corners(&p, 0, below.at, 50, true));
    let straight = way(&m, spot(&m, 0.0, 0.0, -5.0), spot(&m, 0.0, 0.0, 5.0));
    assert!(straight.whole && straight.cost < 10.8, "straight below the bridge: {}", straight.cost);
}
#[test]
fn a_gap_is_jumped() {
    let s = [cube([-12.0, 0.0, -4.0], [0.0, 1.0, 4.0]), cube([1.6, 0.0, -4.0], [9.0, 1.0, 4.0])];
    let m = world(&s, &Body { drop: 3.0, leap: 2.8, climb: 1.2, ..Body::default() });
    let (a, b) = (spot(&m, -6.0, 1.0, 0.0), spot(&m, 5.0, 1.0, 0.0));
    let p = way(&m, a, b);
    assert!(p.whole && p.legs.iter().any(|l| matches!(l.via, crate::Via::Jump(_))), "{p:?}");
    let plain = world(&s, &Body::default());
    let (a, b) = (spot(&plain, -6.0, 1.0, 0.0), spot(&plain, 5.0, 1.0, 0.0));
    let p = way(&plain, a, b);
    assert!(!p.whole && p.end.x > -0.8, "without jumps it stops at the edge: {:?}", p.end);
}
#[test]
fn a_far_jump_finds_its_end_again() {
    let (b, r) = (Body::default(), Raster::default());
    let mut m = world(&[], &b);
    let (from, to) = (Vec3::new(-30.0, 0.0, -30.0), Vec3::new(30.0, 0.0, 30.0));
    m.give(vec![crate::Jump { kind: crate::JumpKind::Given, from, to, poly: 0 }]);
    // Drei Kacheln weiter entsteht ein Hof, dort zählen die Vielecke danach anders
    let yard = [cube([18.0, 0.0, 18.0], [22.0, 2.0, 28.0]), cube([24.0, 0.0, 20.0], [28.0, 2.0, 27.0])];
    let site =
        Site { shapes: &yard, land: &|_, _| Some((0.0, 1.0)), hollow: &|_| false, water: &|_, _| None, marks: &[] };
    m.set(vec![Arc::new(build(&site, &b, &r, (1, 1)))]);
    let hops: Vec<_> = m.slots.iter().flat_map(|s| &s.hops).map(|h| h.to).collect();
    assert_eq!(hops, [spot(&m, 30.0, 0.0, 30.0).poly]);
}
#[test]
fn wild_costs_end_the_search() {
    let m = world(&[cube([-10.0, 0.0, -0.5], [10.0, 3.0, 0.5])], &Body::default());
    let (a, b) = (spot(&m, 0.0, 0.0, -3.0), spot(&m, 0.0, 0.0, 3.0));
    for cost in [-50.0, f32::INFINITY, f32::NAN] {
        let danger = [crate::Danger { at: Vec3::new(9.0, 0.0, 0.0), radius: 8.0, cost }];
        let f = Filter { danger: &danger, ..Default::default() };
        assert!(m.path(&mut Scratch::default(), a, b, &f).unwrap().whole, "danger that costs {cost}");
        let mut f = Filter::default();
        f.cost[crate::GROUND as usize] = cost;
        assert!(!m.path(&mut Scratch::default(), a, b, &f).unwrap().whole, "ground that costs {cost}");
    }
}
/// Nach einem Umbau tragen Vielecke andere Nummern. Reste der Suche davor dürfen nicht in das Feld geraten, sonst führen
/// seine Schritte im Kreis und ein Weg hört nie auf
#[test]
fn a_field_forgets_the_search_before() {
    let yard = |many: i32| -> Vec<Shape> {
        (0..many)
            .map(|k| (-28.0 + (k % 5) as f32 * 5.0, -28.0 + (k / 5) as f32 * 5.0))
            .map(|(x, z)| cube([x, 0.0, z], [x + 1.0, 3.0, z + 1.0]))
            .collect()
    };
    let (b, f, mut s) = (Body::default(), Filter::default(), Scratch::default());
    for (many, x, z) in [(0, -30.0, -30.0), (25, 30.0, 30.0), (3, -30.0, 30.0), (25, -30.0, -30.0), (0, 30.0, -30.0)] {
        let mut all = yard(many);
        all.push(cube([4.0, 0.0, 4.0], [20.0, 3.0, 5.0]));
        let m = world(&all, &b);
        let from = spot(&m, x, 0.0, z);
        let field = m.field(&mut s, from, &f, 1000.0);
        let count = field.polys().count();
        for poly in field.polys() {
            let p = field.path(Spot { poly, at: from.at });
            assert!(p.whole && p.legs.len() <= count, "{} legs, {count} polygons", p.legs.len());
        }
    }
}
#[test]
fn stored_tiles_come_back() {
    let m = world(&[cube([-3.0, 0.0, -3.0], [2.0, 1.0, 2.0])], &Body { drop: 3.0, ..Body::default() });
    let all: Vec<_> = (0..16).filter_map(|s| m.tile(s)).collect();
    let file = crate::write_tiles(all.iter().enumerate().map(|(i, t)| (i as u128, &***t)));
    let back = crate::read_tiles(&file).unwrap();
    assert!(all.iter().enumerate().all(|(i, t)| back[&(i as u128)] == **t) && back.len() == 16);
    assert!(crate::read_tiles(&file[..file.len() - 3]).is_err());
}
#[test]
fn random_yards_are_tight() {
    let mut seed = 7u32;
    let mut r = |a: f32, b: f32| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        a + (b - a) * (seed >> 8) as f32 / (1 << 24) as f32
    };
    for _ in 0..12 {
        let mut shapes = vec![];
        for _ in 0..45 {
            let (x, z, w, d) = (r(-28.0, 28.0), r(-28.0, 28.0), r(0.3, 7.0), r(0.3, 7.0));
            shapes.push(cube([x, 0.0, z], [x + w, r(0.2, 4.0), z + d]));
        }
        let m = world(&shapes, &Body::default());
        sound(&m);
        ways(&m, &mut r);
    }
}
fn ways(m: &Mesh, r: &mut dyn FnMut(f32, f32) -> f32) {
    let mut s = Scratch::default();
    let mut from = None;
    for _ in 0..60 {
        let at = Vec3::new(r(-31.0, 31.0), 0.0, r(-31.0, 31.0));
        let Some(b) = m.nearest(at, 0.5, 0.4) else { continue };
        let Some(a) = from.replace(b) else { continue };
        let p = m.path(&mut s, a, b, &Filter::default()).unwrap();
        assert_eq!(p.whole, m.joined(a, b), "{} -> {}", a.at, b.at);
        // Von Ecke zu Ecke ist wirklich frei
        let mut last = a;
        for c in m.corners(&p, 0, a.at, 200, true) {
            let hit = m.ray(last, c.at);
            let gap = crate::flat(hit.at.at - c.at).length();
            assert!(hit.at.poly != NONE && gap < 0.05, "{last:?} -> {c:?}: {hit:?}");
            last = Spot { at: c.at, poly: p.legs[c.leg].poly };
        }
    }
}
/// Messen: cargo test --release -p skald-nav how_fast -- --ignored --nocapture
#[test]
#[ignore]
fn how_fast() {
    let mut seed = 3u32;
    let mut r = |a: f32, b: f32| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        a + (b - a) * (seed >> 8) as f32 / (1 << 24) as f32
    };
    let mut shapes = vec![];
    for _ in 0..70 {
        let (x, z, w, d) = (r(-30.0, 28.0), r(-30.0, 28.0), r(0.3, 5.0), r(0.3, 5.0));
        shapes.push(cube([x, 0.0, z], [x + w, r(0.2, 4.0), z + d]));
    }
    let ms = |t: std::time::Instant| t.elapsed().as_secs_f64() * 1e3;
    for b in [Body::default(), Body { drop: 3.0, leap: 2.4, climb: 1.1, ..Body::default() }] {
        let t = std::time::Instant::now();
        let m = world(&shapes, &b);
        println!("tile {:.2} ms, {} polygons, {:.1} KB per tile", ms(t) / 16.0, m.polys, m.bytes() as f64 / 16e3);
        let spots: Vec<Spot> =
            (0..400).filter_map(|_| m.nearest(Vec3::new(r(-31.0, 31.0), 0.0, r(-31.0, 31.0)), 1.0, 0.5)).collect();
        let (mut s, f) = (Scratch::default(), Filter::default());
        let (t, mut open) = (std::time::Instant::now(), 0);
        for k in 0..20000 {
            m.path(&mut s, spots[k % spots.len()], spots[(k * 7 + 3) % spots.len()], &f);
            open += s.visited;
        }
        println!("path {:.4} ms, {} polygons opened each", ms(t) / 20000.0, open / 20000);
        let t = std::time::Instant::now();
        let hits =
            (0..100000).filter(|k| m.ray(spots[k % spots.len()], spots[(k * 7 + 3) % spots.len()].at).wall.is_some());
        let n = hits.count();
        println!("ray {:.5} ms, {n} hits", ms(t) / 1e5);
        let t = std::time::Instant::now();
        let n = (0..100000).filter(|k| m.nearest(spots[k % spots.len()].at + 0.2, 0.8, 1.2).is_some()).count();
        println!("nearest {:.5} ms, {n} found", ms(t) / 1e5);
    }
}
