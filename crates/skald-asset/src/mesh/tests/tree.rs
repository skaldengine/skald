use super::*;
use glam::{Vec2, Vec3Swizzles};
use std::f32::consts::TAU;

const HIGH: f32 = 12.0;

#[derive(Clone, Copy)]
struct Size {
    rings: u32,
    sides: u32,
    cards: u32,
}

fn stem(y: f32) -> (Vec2, f32) {
    (Vec2::new((y * 0.5).sin() * 0.15, 0.0), 0.3 - y * 0.015 + 0.15 * (-2.0 * y).exp())
}
fn tree(Size { rings, sides, cards }: Size) -> RawMesh {
    let mut m = RawMesh { materials: vec!["bark".into(), "leaf".into()], ..Default::default() };
    for (r, s) in (0..=rings).flat_map(|r| (0..sides).map(move |s| (r, s))) {
        let (y, n) = (r as f32 / rings as f32 * HIGH, Vec2::from_angle(s as f32 / sides as f32 * TAU));
        let (mid, wide) = stem(y);
        let knob = if (r + 2 * s) % 3 == 0 { 0.02 } else { -0.01 };
        let p = mid + n * (wide + knob);
        let uv = [s as f32 / sides as f32, y];
        let normal = pack_normal(Vec3::new(n.x, 0.0, n.y));
        m.vertices.push(Vertex { pos: [p.x, y, p.y], normal, uv, color: [255; 4], ..Default::default() });
        if r < rings {
            let (a, b) = (r * sides + s, r * sides + (s + 1) % sides);
            m.indices.extend([a, a + sides, b, b, a + sides, b + sides]);
            m.tri_material.extend([0, 0]);
        }
    }
    for k in 0..cards {
        let part = |step: f32| (k as f32 * step).fract();
        let (turn, up) = (Vec2::from_angle(k as f32 * 2.399_963), part(0.754_878) * 2.0 - 1.0);
        let out = turn * (1.0 - up * up).sqrt();
        let mid = Vec3::new(0.0, 11.0, 0.0) + Vec3::new(out.x, up, out.y) * (4.0 * part(0.569_84).cbrt());
        let lean = Vec3::new(part(0.618_034) - 0.5, part(0.414_214) - 0.5, part(0.732_051) - 0.5).normalize();
        let (long, wide) = (lean * 0.35, lean.any_orthonormal_vector() * 0.35);
        let first = m.vertices.len() as u32;
        for (p, uv) in [
            (mid - long - wide, [0.0, 0.0]),
            (mid - long + wide, [1.0, 0.0]),
            (mid + long + wide, [1.0, 1.0]),
            (mid + long - wide, [0.0, 1.0]),
        ] {
            let normal = pack_normal(Vec3::Y);
            m.vertices.push(Vertex { pos: p.into(), normal, uv, color: [255; 4], ..Default::default() });
        }
        m.indices.extend([first, first + 1, first + 2, first, first + 2, first + 3]);
        m.tri_material.extend([1, 1]);
    }
    m
}
fn seen_by_rays(m: &Model, level: usize) -> [Vec<[Vec3; 3]>; 2] {
    let (l, mut out) = (&m.levels[level], [vec![], vec![]]);
    for p in l.first..l.first + l.count {
        let p = m.part(p as usize).unwrap();
        let at = p.places(&m.grid);
        p.tris.iter().for_each(|t| out[t.material as usize].push(t.v.map(|i| at[i as usize])));
    }
    out
}
fn area(all: &[[Vec3; 3]]) -> f32 {
    all.iter().map(|[a, b, c]| (*b - *a).cross(*c - *a).length() * 0.5).sum()
}

fn away(p: Vec3, [a, b, c]: [Vec3; 3]) -> f32 {
    let n = (b - a).cross(c - a).normalize();
    let flat = p - n * (p - a).dot(n);
    let sides = [(a, b), (b, c), (c, a)];
    if sides.iter().all(|(u, v)| (*v - *u).cross(flat - *u).dot(n) >= 0.0) {
        return p.distance(flat);
    }
    let edge =
        |(u, v): (Vec3, Vec3)| p.distance(u + (v - u) * ((p - u).dot(v - u) / u.distance_squared(v)).clamp(0.0, 1.0));
    sides.map(edge).into_iter().fold(f32::MAX, f32::min)
}
fn off_the_bark(p: Vec3, bark: &[[Vec3; 3]], Size { rings, sides, .. }: Size) -> f32 {
    let turn = (p.xz() - stem(p.y).0).to_angle().rem_euclid(TAU);
    let (r, s) = ((p.y / HIGH * rings as f32) as i32, (turn / TAU * sides as f32) as i32);
    let mut off = f32::MAX;
    for (r, s) in (r - 1..r + 2).flat_map(|r| (s - 1..s + 2).map(move |s| (r, s))) {
        let at = r.clamp(0, rings as i32 - 1) * sides as i32 + s.rem_euclid(sides as i32);
        off = bark[at as usize * 2..][..2].iter().map(|t| away(p, *t)).fold(off, f32::min);
    }
    off
}

fn wood_stays(size: Size) {
    let raw = tree(size);
    let whole = [0, 1].map(|k| {
        let of = raw.indices.chunks_exact(3).zip(&raw.tri_material).filter(|t| *t.1 == k);
        of.map(|(t, _)| [0, 1, 2].map(|k| Vec3::from(raw.vertices[t[k] as usize].pos))).collect::<Vec<_>>()
    });
    let m = saved(&raw.cook(&["leaf".into()], &[]).unwrap(), &format!("tree{}", size.rings));
    let [bark, leaves] = seen_by_rays(&m, 0);
    let points = |[a, b, c]: &[Vec3; 3]| [*a, (*a + *b) * 0.5, (*b + *c) * 0.5, (*c + *a) * 0.5, (*a + *b + *c) / 3.0];
    let off = bark.iter().flat_map(points).map(|p| off_the_bark(p, &whole[0], size)).fold(0.0, f32::max);
    let told = format!("{} of {} bark, {} leaves, {:?}", bark.len(), whole[0].len(), leaves.len(), m.levels);
    assert!(off < 0.005, "the trunk is off by {off} m: {told}");
    assert!((area(&bark) / area(&whole[0]) - 1.0).abs() < 0.03 && m.info.rt_error <= 0.002, "{told}");
    let full = area(&leaves) / area(&whole[1]);
    assert!((0.95..2.1).contains(&full), "{full} times the area of the leaves: {told}");
    assert!(m.levels.last().unwrap().tris * 4 < m.levels[0].tris, "{told}");
}

#[test]
fn wood_just_above_eight_thousand_triangles_stays_in_its_place_for_rays() {
    wood_stays(Size { rings: 240, sides: 24, cards: 3500 });
}
#[test]
fn wood_above_every_budget_stays_in_its_place_for_rays() {
    wood_stays(Size { rings: 640, sides: 150, cards: 55_000 });
}
