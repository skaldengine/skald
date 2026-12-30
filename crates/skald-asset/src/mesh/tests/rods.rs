use super::{cut, errors, thick::made, thick::sums};
use crate::mesh::{Mesh, RawMesh, Vertex, hierarchy::Care, pack_normal};
use glam::Vec3;
use std::f32::consts::TAU;

const RINGS: u32 = 16;
const SIDES: u32 = 6;

fn tree(branches: u32) -> RawMesh {
    let mut m = RawMesh { materials: vec!["bark".into()], ..Default::default() };
    for b in 0..branches {
        let (sin, cos) = (b as f32 * 2.4).sin_cos();
        let way = Vec3::new(cos, 0.3 + (b % 7) as f32 * 0.1, sin).normalize();
        let side = way.cross(Vec3::Y).normalize();
        let up = side.cross(way);
        let long = 1.0 + (b % 5) as f32 * 0.4;
        let first = m.vertices.len() as u32;
        for (r, s) in (0..RINGS).flat_map(|r| (0..SIDES).map(move |s| (r, s))) {
            let t = r as f32 / (RINGS - 1) as f32;
            let (sin, cos) = (s as f32 / SIDES as f32 * TAU).sin_cos();
            let n = side * cos + up * sin;
            let mid = Vec3::Y * (1.0 + b as f32 * 0.1) + way * t * long + up * t * t * 0.2;
            let pos = (mid + n * 0.011 * (1.0 - t * 0.5)).into();
            m.vertices.push(Vertex { pos, normal: pack_normal(n), color: [255; 4], ..Default::default() });
        }
        for (r, s) in (0..RINGS - 1).flat_map(|r| (0..SIDES).map(move |s| (r, s))) {
            let (a, b) = (first + r * SIDES + s, first + r * SIDES + (s + 1) % SIDES);
            m.indices.extend([a, a + SIDES, b, b, a + SIDES, b + SIDES]);
        }
    }
    m.tri_material = vec![0; m.indices.len() / 3];
    m
}

fn both(raw: &RawMesh) -> [Mesh; 2] {
    [false, true].map(|rods| made(raw, Care { thick: true, turned: true, rods }, true))
}

fn seen(m: &Mesh, error: f32) -> (usize, f32) {
    let all = cut(m, error);
    let area = |v: &[[f32; 3]; 3]| {
        let [a, b, c] = v.map(Vec3::from);
        (b - a).cross(c - a).length() * 0.5
    };
    (all.len(), all.iter().map(area).sum())
}

#[test]
fn many_thin_branches_keep_their_area_on_every_level() {
    let raw = tree(60);
    let [plain, rods] = both(&raw);
    let (tris, full) = seen(&plain, 0.0);
    assert_eq!(tris, raw.tri_material.len());
    let mut levels = [errors(&plain), errors(&rods)].concat();
    levels.sort_by(f32::total_cmp);
    levels.dedup();
    let least = levels.iter().map(|e| seen(&plain, *e).1).fold(f32::MAX, f32::min);
    assert!(least < full * 0.1, "without the rule {least} of {full} m² are left, so this tests nothing");
    for e in levels {
        let ((before, _), (now, area)) = (seen(&plain, e), seen(&rods, e));
        assert!(area > full * 0.7 && area < full * 1.2, "error {e}: {area} of {full} m² with {now} triangles");
        assert!(now as f32 <= before as f32 * 1.1 + tris as f32 * 0.03, "error {e}: {now} triangles, before {before}");
    }
    let sum = |m: &Mesh| m.clusters.iter().map(|c| c.tris()).sum::<usize>();
    assert!(sum(&rods) as f32 <= sum(&plain) as f32 * 1.1, "{} triangles, before {}", sum(&rods), sum(&plain));
}

#[test]
fn a_few_thin_parts_stay_as_they_were() {
    let [plain, rods] = both(&tree(10));
    assert!(sums(&plain) == sums(&rods), "ten branches are no crowd");
}
