use super::*;
use std::cell::Cell;

thread_local! {
    static OLD: Cell<usize> = const { Cell::new(0) };
}
fn old() {
    OLD.with(|t| t.set(t.get() + 1));
}
fn was_taken(d: &ScatterDesc, p: Vec2) -> bool {
    let near = |l: &Vec<Vec2>| {
        let one = |w: &[Vec2]| {
            old();
            let (ab, ap) = (w[1] - w[0], p - w[0]);
            (ap - ab * (ap.dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0)).length()
        };
        l.windows(2).map(one).fold(f32::MAX, f32::min)
    };
    let circle = |c: &[f32; 3]| {
        old();
        p.distance(Vec2::new(c[0], c[1])) < c[2]
    };
    d.avoid.iter().any(circle) || d.paths.iter().chain([&d.path]).any(|l| near(l) < d.path_width)
}
fn was_inside(line: &[Vec2], p: Vec2) -> bool {
    let edges = (0..line.len()).map(|i| (line[i], line[(i + 1) % line.len()]));
    let over = |(a, b): &(Vec2, Vec2)| {
        old();
        (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x
    };
    line.len() > 2 && edges.filter(over).count() % 2 == 1
}
fn before(d: &ScatterDesc) -> Vec<Placed> {
    let mut r = Rng(d.seed.wrapping_mul(0x5851F42D4C957F2D));
    let mut out: Vec<Placed> = vec![];
    let (band, areas) = (Band::new(&d.along), Areas::new(&d.areas, d.row, d.margin));
    let mut grid = Grid::new(d.spacing * d.scale[0].max(d.scale[1]));
    let mut tries = 0;
    while (out.len() as u32) < d.count && tries < d.count * 30 {
        tries += 1;
        let Draw::Spot(spot) = d.draw(&mut r, None, (&band, &areas), None) else { continue };
        let dice: [f32; 6] = std::array::from_fn(|_| r.f());
        let scale = d.scale[0] + (d.scale[1] - d.scale[0]) * dice[1] * dice[1];
        if d.along.len() > 1 && !d.areas.is_empty() && !d.areas.iter().any(|a| was_inside(a, spot.p)) {
            continue;
        }
        let bare = d.clump > 0.0 && noise(spot.p.x * 0.45, spot.p.y * 0.45, d.seed) < d.clump * 0.62;
        if was_taken(d, spot.p) || bare || (d.spacing > 0.0 && grid.crowded(&out, spot.p, scale, d.spacing)) {
            continue;
        }
        let Some((y, n)) = d.stand(None, &spot) else { continue };
        if d.spacing > 0.0 {
            grid.add(spot.p, out.len() as u32);
        }
        out.push(d.settle(Vec3::new(spot.p.x, y, spot.p.y), n, scale, dice));
    }
    out
}
fn bits(all: &[Placed]) -> Vec<(usize, [u32; 9])> {
    let one = |p: &Placed| {
        let ([x, y, z], [i, j, k, w]) = (p.pos.to_array(), p.rot.to_array());
        (p.model, [x, y, z, i, j, k, w, p.scale, p.variation].map(f32::to_bits))
    };
    all.iter().map(one).collect()
}
fn round(mid: Vec2, r: f32, count: usize) -> Vec<Vec2> {
    let at = |k: usize| {
        let wide = r * if k % 2 == 0 { 1.0 } else { 0.7 };
        mid + Vec2::from_angle(k as f32 * TAU / count as f32) * wide
    };
    (0..count).map(at).collect()
}
fn wood() -> ScatterDesc {
    let mut r = Rng(5);
    let mut at = |wide: f32| Vec2::new(r.f() - 0.5, r.f() - 0.5) * wide;
    let mut path = vec![Vec2::new(-400.0, 0.0)];
    (0..500).for_each(|k| path.push(Vec2::new(k as f32 * 1.6 - 400.0, (k as f32 * 0.05).sin() * 90.0) + at(1.0)));
    let mut avoid: Vec<[f32; 3]> = (0..300).map(|_| at(800.0)).map(|p| [p.x, p.y, 1.0 + p.x.abs() * 0.03]).collect();
    avoid.extend([[0.0, 300.0, 90.0], [50.0, 50.0, 0.0], [60.0, 60.0, -3.0]]);
    let mut areas: Vec<Vec<Vec2>> = (0..60).map(|k| round(at(700.0), 45.0, 3 + k % 9)).collect();
    areas.extend([round(Vec2::ZERO, 330.0, 400), vec![Vec2::ZERO, Vec2::ONE]]);
    areas.push([[0.0, 0.0], [40.0, 0.0], [40.0, 40.0], [0.0, 40.0]].map(Vec2::from).to_vec());
    ScatterDesc {
        models: vec!["a".into(), "b".into()],
        count: 3000,
        radius: [0.0, 420.0],
        avoid,
        paths: vec![path, vec![Vec2::ZERO], vec![Vec2::splat(-90.0), Vec2::splat(-90.0), Vec2::new(200.0, -90.0)]],
        path: vec![Vec2::new(0.0, -300.0), Vec2::new(0.0, 300.0)],
        path_width: 2.5,
        areas,
        spacing: 1.5,
        clump: 0.3,
        ..Default::default()
    }
}
fn corners(d: &ScatterDesc) -> Vec<Vec2> {
    let lines = d.paths.iter().chain([&d.path]).chain(&d.areas).flatten().copied();
    let mut all: Vec<Vec2> = lines.collect();
    for c in &d.avoid {
        let (mid, r) = (Vec2::new(c[0], c[1]), c[2]);
        all.extend([mid, mid + Vec2::X * r, mid - Vec2::X * r, mid + Vec2::Y * r, mid - Vec2::Y * r]);
    }
    for p in d.paths[0].iter().step_by(3) {
        all.extend([*p + Vec2::Y * d.path_width, *p - Vec2::X * d.path_width]);
    }
    all
}
#[test]
fn every_place_is_judged_as_before() {
    let d = wood();
    let (taken, areas) = (Taken::new(&d), Areas::new(&d.areas, 0.0, 0.0));
    let mut all = corners(&d);
    all.extend(taken.near.iter().flat_map(|c| c.corners()));
    all.extend(areas.corners());
    let mut r = Rng(9);
    all.extend((0..20_000).map(|_| Vec2::new(r.f() - 0.5, r.f() - 0.5) * 1000.0));
    all.extend([Vec2::splat(1e9), Vec2::splat(-1e9), Vec2::NAN, Vec2::INFINITY]);
    let next = |x: f32| [f32::from_bits(x.to_bits().wrapping_sub(1)), x, f32::from_bits(x.to_bits() + 1)];
    let (mut free, mut inside) = (0, 0);
    for p in all.iter().flat_map(|p| next(p.x).into_iter().zip(next(p.y))).map(Vec2::from) {
        let was = (was_taken(&d, p), d.areas.iter().any(|a| was_inside(a, p)));
        assert_eq!((taken.holds(p), areas.holds(p)), was, "{p}");
        (free, inside) = (free + !was.0 as usize, inside + was.1 as usize);
    }
    assert!(free > 10_000 && inside > 10_000, "{free} {inside}");
}
#[test]
fn the_same_plants_stand_at_the_same_places() {
    let whole = wood();
    let along = whole.paths[0].clone();
    let alone = ScatterDesc { areas: vec![], ..whole.clone() };
    let band = ScatterDesc { along, radius: [1.0, 30.0], count: 1500, ..whole.clone() };
    let rows = ScatterDesc { row: 2.0, clump: 0.0, ..whole.clone() };
    let rim = ScatterDesc { margin: 3.0, count: 800, ..whole.clone() };
    let everywhere = ScatterDesc { path_width: f32::INFINITY, count: 9, ..alone.clone() };
    for (what, d) in [("areas", whole), ("round", alone), ("band", band), ("rows", rows), ("rim", rim)] {
        let (new, old) = (d.place(None, None, None), before(&d));
        assert_eq!(bits(&new), bits(&old), "{what}");
        assert!(new.len() > 300, "{what}: {}", new.len());
    }
    assert!(everywhere.place(None, None, None).is_empty() && before(&everywhere).is_empty());
}
#[test]
fn a_place_asks_only_what_lies_near() {
    let d = ScatterDesc { along: wood().paths[0].clone(), radius: [1.0, 30.0], count: 1500, ..wood() };
    let count = |c: &'static std::thread::LocalKey<Cell<usize>>, work: &dyn Fn() -> Vec<Placed>| {
        c.set(0);
        assert!(work().len() > 300);
        c.get()
    };
    let (new, old) = (count(&ASKED, &|| d.place(None, None, None)), count(&OLD, &|| before(&d)));
    assert!(new * 10 < old, "{new} questions instead of {old}");
}
