use super::*;
use crate::height::Soil;
use rayon::ThreadPoolBuilder;
use skald_drive::{Surfaces, track::TrackDesc};
use std::{
    cell::Cell,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering::Relaxed},
    },
};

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
fn before(d: &ScatterDesc, h: Option<&Height>, on: Option<&Surface>, road: Option<&Road>) -> Vec<Placed> {
    let mut r = Rng(d.seed.wrapping_mul(0x5851F42D4C957F2D));
    let mut out: Vec<Placed> = vec![];
    let (band, areas) = (Band::new(&d.along), Areas::new(&d.areas, d.row, d.margin));
    let mut grid = Grid::new(d.spacing * d.scale[0].max(d.scale[1]));
    let other = on.is_some() || d.verge[1] > 0.0 || d.road[1] > 0.0 || d.along.len() > 1;
    let mut tries = 0;
    while (out.len() as u32) < d.count && tries < d.count * 30 {
        tries += 1;
        let spot = match d.draw(&mut r, on, (&band, &areas), road) {
            Draw::Spot(s) => s,
            Draw::Miss => continue,
            Draw::Never => break,
        };
        let dice: [f32; 6] = std::array::from_fn(|_| r.f());
        let scale = d.scale[0] + (d.scale[1] - d.scale[0]) * dice[1] * dice[1];
        if other && !d.areas.is_empty() && !d.areas.iter().any(|a| was_inside(a, spot.p)) {
            continue;
        }
        if d.verge[1] <= 0.0 && road.is_some_and(|r| r.outside(spot.p.x, spot.p.y) < d.road[0].max(0.2)) {
            continue;
        }
        let bare = d.clump > 0.0 && noise(spot.p.x * 0.45, spot.p.y * 0.45, d.seed) < d.clump * 0.62;
        if was_taken(d, spot.p) || bare || (d.spacing > 0.0 && grid.crowded(&out, spot.p, scale, d.spacing)) {
            continue;
        }
        let Some((y, n)) = was_standing(d, h, &spot) else { continue };
        if d.spacing > 0.0 {
            grid.add(spot.p, out.len() as u32);
        }
        out.push(d.settle(Vec3::new(spot.p.x, y, spot.p.y), n, scale, dice));
    }
    out
}
fn was_standing(d: &ScatterDesc, h: Option<&Height>, spot: &Spot) -> Option<(f32, Vec3)> {
    let p = spot.p;
    let ground = h.map_or((0.0, Vec3::Y), |h| (h.at(p.x, p.y), h.normal(p.x, p.y)));
    let (y, n) = spot.on.unwrap_or(ground);
    if spot.on.is_some() && h.is_some_and(|h| h.covers(p.x, p.y)) && y < ground.0 {
        return None;
    }
    let flat = n.y >= d.max_slope.to_radians().cos();
    (flat && (d.height[0]..=d.height[1]).contains(&y)).then_some((y, n))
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
        let (new, old) = (d.place(None, None, None), before(&d, None, None, None));
        assert_eq!(bits(&new), bits(&old), "{what}");
        assert!(new.len() > 300, "{what}: {}", new.len());
    }
    assert!(everywhere.place(None, None, None).is_empty() && before(&everywhere, None, None, None).is_empty());
}
#[test]
fn a_place_asks_only_what_lies_near() {
    let d = ScatterDesc { along: wood().paths[0].clone(), radius: [1.0, 30.0], count: 1500, ..wood() };
    let alone = ThreadPoolBuilder::new().num_threads(1).build().unwrap();
    let count = |c: &'static std::thread::LocalKey<Cell<usize>>, work: &(dyn Fn() -> Vec<Placed> + Sync)| {
        alone.install(|| {
            c.set(0);
            assert!(work().len() > 300);
            c.get()
        })
    };
    let (new, old) = (count(&ASKED, &|| d.place(None, None, None)), count(&OLD, &|| before(&d, None, None, None)));
    assert!(new * 10 < old, "{new} questions instead of {old}");
}
struct Hills(AtomicUsize, AtomicUsize);
impl Soil for Hills {
    fn at(&self, p: Vec2) -> f32 {
        self.0.fetch_add(1, Relaxed);
        (p.x * 0.05).sin() * 6.0 + (p.y * 0.07).cos() * 5.0 - 1.0
    }
    fn normal(&self, p: Vec2) -> Vec3 {
        self.1.fetch_add(1, Relaxed);
        Vec3::new((p.x * 0.05).cos() * -0.3, 1.0, (p.y * 0.07).sin() * 0.35).normalize()
    }
    fn wide(&self, p: Vec2) -> f32 {
        self.at(p)
    }
    fn gap(&self, _: Vec3) -> bool {
        false
    }
    fn open(&self, _: Vec2) -> bool {
        false
    }
    fn size(&self) -> (f32, usize) {
        (1000.0, 1001)
    }
}
fn course() -> Road {
    let text = r#"
columns = "x z y width bank"
shoulder = 3
points = """
0 0 0
0 -200 2
30 -260 3 11 3
120 -280 6
200 -220 9
190 -100 6 12 -2
140 -40 2
160 60 0
90 110 -1
20 80 0
"""
[[patch]]
from = 230
to = 330
side = "left"
width = 10
gap = 3
"#;
    Road::new(&TrackDesc::parse(text).unwrap(), &Surfaces::default(), &|_, _| 0.0).unwrap()
}
#[test]
fn beside_a_road_and_on_hills_stand_the_same_plants() {
    let (road, hills) = (course(), Arc::new(Hills(0.into(), 0.into())));
    let height = Height::of_land(hills.clone()).moved(Vec3::new(3.0, 0.5, -2.0));
    let plain = ScatterDesc { models: vec!["a".into(), "b".into()], count: 4000, max_slope: 18.0, ..wood() };
    let free = ScatterDesc { areas: vec![], ..plain.clone() };
    let field = ScatterDesc { road: [0.6, 30.0], ..free.clone() };
    let away = ScatterDesc { road: [11.0, 0.0], ..plain.clone() };
    let parts = ScatterDesc { road: [0.6, 30.0], ..plain.clone() };
    let far = ScatterDesc { road: [20.0, 90.0], clump: 0.8, ..free.clone() };
    let verge = ScatterDesc { verge: [1.0, 2.6], spacing: 0.6, count: 2500, ..free.clone() };
    let full = ScatterDesc { spacing: 3.0, clump: 0.0, ..verge.clone() };
    let round = ScatterDesc { radius: [0.0, 300.0], ..free.clone() };
    let tris: Vec<[Vec3; 3]> = (0..400)
        .map(|k| Vec3::new((k % 20) as f32 * 9.0, (k % 7) as f32, (k / 20) as f32 * -9.0))
        .map(|p| [p, p + Vec3::new(0.0, 0.4, 9.0), p + Vec3::new(9.0, 0.0, 0.0)])
        .collect();
    let roof = Surface::new(vec![(Arc::new(tris), glam::Mat4::IDENTITY)], 60.0);
    let on = ScatterDesc { center: Vec2::new(80.0, -80.0), radius: [5.0, 95.0], max_slope: 60.0, ..free.clone() };
    let cases = [
        ("field", field, None),
        ("parts", parts, None),
        ("far", far, None),
        ("verge", verge, None),
        ("full", full, None),
        ("round", round, None),
        ("roof", on, Some(&roof)),
        ("away", away, None),
    ];
    for (what, d, on) in &cases {
        for h in [None, Some(&height)] {
            let old = before(d, h, *on, Some(&road));
            let few = ThreadPoolBuilder::new().num_threads(3).build().unwrap();
            for new in [d.place(h, *on, Some(&road)), few.install(|| d.place(h, *on, Some(&road)))] {
                assert!(new.len() > 100, "{what}: {}", new.len());
                assert_eq!(bits(&new), bits(&old), "{what}");
            }
        }
    }
    assert!(cases[4].1.place(None, None, Some(&road)).len() < 2500);
    let away = cases[7].1.place(None, None, Some(&road));
    assert!(away.iter().all(|p| road.outside(p.pos.x, p.pos.z) >= 11.0));
    let asked = |d: &ScatterDesc, on| {
        hills.0.store(0, Relaxed);
        hills.1.store(0, Relaxed);
        let n = d.place(Some(&height), on, None).len();
        (hills.0.load(Relaxed), hills.1.load(Relaxed), n)
    };
    let (at, normal, n) = asked(&cases[6].1, Some(&roof));
    assert!(normal == 0 && at >= n, "{at} heights and {normal} slopes for {n} plants with a place of their own");
    let bare = ScatterDesc { avoid: vec![], paths: vec![], path: vec![], clump: 0.0, max_slope: 90.0, ..free };
    let (at, normal, n) = asked(&bare, None);
    assert!(at == normal && at < n * 2, "{at} heights and {normal} slopes for {n} plants");
}
