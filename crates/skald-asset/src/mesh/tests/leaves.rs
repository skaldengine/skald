use super::*;
use std::f32::consts::TAU;

const TWIGS: usize = 240;
const STEPS: usize = 21;

fn plant(gap: f32) -> RawMesh {
    let mut m = RawMesh { materials: vec!["twig".into()], ..Default::default() };
    let mut end = Vec3::ZERO;
    for k in 0..TWIGS {
        let turn = k as f32 * 2.399_963;
        let out = Vec3::new(turn.cos(), 0.6, turn.sin()).normalize();
        let side = out.cross(Vec3::Y).normalize() * 0.02;
        let mut root = Vec3::new(0.0, 1.0 + k as f32 * 0.04, 0.0) + out * (0.3 + (turn % TAU) * 0.2);
        if k == 1 {
            root = end + Vec3::X * gap;
        }
        let first = m.vertices.len() as u32;
        for s in 0..=STEPS {
            let mid = root + out * (s as f32 / STEPS as f32 * 0.6);
            for p in [mid, mid + side] {
                m.vertices.push(Vertex { pos: p.into(), normal: pack_normal(Vec3::Y), ..Default::default() });
            }
            end = mid;
        }
        for i in (0..STEPS as u32).map(|s| first + s * 2) {
            m.indices.extend([i, i + 1, i + 2, i + 1, i + 3, i + 2]);
            m.tri_material.extend([0; 2]);
        }
    }
    m
}
fn area(all: &[[[f32; 3]; 3]]) -> f32 {
    let one = |t: &[[f32; 3]; 3]| {
        let [a, b, c] = t.map(Vec3::from);
        (b - a).cross(c - a).length() * 0.5
    };
    all.iter().map(one).sum()
}

#[test]
fn two_twigs_that_touch_do_not_cost_a_plant_its_leaves() {
    let [apart, close] = [0.01, 4e-6].map(|gap| plant(gap).cook(&[], &[]).unwrap());
    let whole = area(&cut(&apart, 0.0));
    for error in [0.05, 0.2, 0.5, 1.0, 4.0] {
        let [a, b] = [&apart, &close].map(|m| area(&cut(m, error)) / whole);
        assert!(a > 0.3 && (b / a - 1.0).abs() < 0.1, "{error} m allowed: {b} of the leaves, {a} without the touch");
    }
}

#[test]
fn leaves_that_touch_are_not_joined() {
    let mut m = plant(4e-6);
    assert!(m.has_leaves() && !bumpy(20).has_leaves());
    let old: Vec<_> = m.vertices.iter().map(|v| v.pos).collect();
    m.join_corners();
    assert!(m.vertices.iter().zip(&old).all(|(v, old)| v.pos == *old), "leaves stay where they are");
}
