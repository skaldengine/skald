use super::{errors, rods::whole_tree};
use crate::mesh::{Mesh, RawMesh, Vertex, pack_normal, parts::limbs};
use glam::Vec3;

const CARDS: u32 = 900;

fn with_cards(mut m: RawMesh) -> RawMesh {
    m.materials.push("twigs".into());
    for k in 0..CARDS {
        let part = |step: f32| (k as f32 * step).fract();
        let (sin, cos) = (k as f32 * 2.4).sin_cos();
        let mid = Vec3::new(cos, 0.0, sin) * (0.4 + 1.6 * part(0.569_84)) + Vec3::Y * (1.5 + 6.0 * part(0.754_878));
        let long = Vec3::new(part(0.618_034) - 0.5, part(0.414_214) - 0.5, part(0.732_051) - 0.5).normalize() * 0.15;
        let wide = long.any_orthonormal_vector() * 0.15;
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

fn wood(m: &Mesh, error: f32) -> f32 {
    let mut sum = 0.0;
    for c in m.clusters.iter().filter(|c| c.material() == 0 && c.in_cut(error)) {
        for t in 0..c.tris() {
            let [a, b, c] = m.corners(c, t).map(|i| Vec3::from(m.vertices[i as usize].pos));
            sum += (b - a).cross(c - a).length() * 0.5;
        }
    }
    sum
}

#[test]
fn branches_that_carry_cards_with_twigs_stay_at_a_distance() {
    let m = with_cards(whole_tree()).cook(&["twigs".into()], &[]).unwrap();
    let full = wood(&m, 0.0);
    let mut levels = errors(&m);
    levels.dedup();
    let near: Vec<f32> = levels.into_iter().filter(|e| *e < 0.4).collect();
    assert!(near.iter().any(|e| *e > 0.1), "no level for a distance: {near:?}");
    for e in near {
        let left = wood(&m, e);
        assert!(left > full * 0.7, "error {e}: {left} of {full} m² of the wood are left");
    }
}

fn parts(long: &[f32]) -> ([Vec<u32>; 2], Vec<Vertex>) {
    let mut out = (vec![], vec![]);
    for (k, l) in long.iter().enumerate() {
        let at = Vec3::X * k as f32;
        for p in [at, at + Vec3::Y * *l, at + Vec3::Z * 0.01] {
            out.0.push(out.1.len() as u32);
            out.1.push(Vertex { pos: p.into(), ..Default::default() });
        }
    }
    ([out.0.clone(), out.0], out.1)
}

#[test]
fn long_parts_are_limbs_but_a_lone_trunk_is_none() {
    let ([idx, id], verts) = parts(&[4.0, 0.1, 1.0, 0.2]);
    let [large, small] = limbs(&idx, &verts, &id, 0.3).unwrap();
    assert_eq!((large, small), (vec![0, 1, 2, 6, 7, 8], vec![3, 4, 5, 9, 10, 11]));
    let ([idx, id], verts) = parts(&[4.0, 0.1, 0.2]);
    assert!(limbs(&idx, &verts, &id, 0.3).is_none());
}
