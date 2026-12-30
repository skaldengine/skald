use super::*;
use std::collections::HashSet;

const BADGES: u32 = 300;

fn body_with_badges() -> RawMesh {
    let mut m = bumpy(60);
    m.tri_material.fill(0);
    for k in 0..BADGES {
        let (x, z) = ((k % 20) as f32 * 0.5, (k / 20) as f32 * 0.6);
        let n = m.vertices.len() as u32;
        for i in 0..18 {
            let pos = [x + (i / 2) as f32 * 0.03, 0.25, z + (i % 2) as f32 * 0.08];
            m.vertices.push(Vertex { pos, normal: pack_normal(Vec3::Y), color: [255; 4], ..Default::default() });
        }
        for i in (0..16).step_by(2) {
            m.indices.extend([0, 1, 2, 2, 1, 3].map(|q| n + i + q));
            m.tri_material.extend([1, 1]);
        }
    }
    m
}
fn badges(m: &Mesh, error: f32) -> (usize, f32) {
    let on = cut(m, error).into_iter().filter(|t| t.iter().all(|p| p[1] == 0.25)).collect::<Vec<_>>();
    let nr = |t: &[[f32; 3]; 3]| ((t[0][0] / 0.5) as u32, (t[0][2] / 0.6 + 0.01) as u32);
    let area = |t: &[[f32; 3]; 3]| {
        let v = t.map(Vec3::from);
        (v[1] - v[0]).cross(v[2] - v[0]).length() * 0.5
    };
    (on.iter().map(nr).collect::<HashSet<_>>().len(), on.iter().map(area).sum())
}

#[test]
fn stickers_stay_until_they_are_smaller_than_the_error() {
    let m = body_with_badges().cook_with(&[], &[], &["b".into()]).unwrap();
    let full = badges(&m, 0.0);
    assert_eq!(full.0, BADGES as usize);
    for error in [0.01, 0.03, 0.06] {
        let left = badges(&m, error);
        assert!(left.0 == full.0 && left.1 > full.1 * 0.8, "{error}: {left:?} of {full:?}");
    }
}
