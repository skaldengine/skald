use super::{mesh::vert, solid::lathe};
use glam::Vec3;
use skald_asset::{
    RawMesh,
    make::{rnd, st},
};

const STILL: f32 = 0.01;
const SWAY: f32 = 0.11;

pub fn tree(seed: u32, tall: f32) -> RawMesh {
    let mut m = RawMesh::default();
    lathe(&mut m, "bark", 20, 40, seed, |a, t| {
        let root = 0.12 * st(0.09, 0.0, t) * (1.0 + 0.5 * (a * 5.0 + seed as f32).sin());
        ((0.021 * tall * (1.0 - t).powf(0.85) + root).max(0.0) * (t < 1.0) as u32 as f32, t * tall - 0.3)
    });
    m.vertices.iter_mut().for_each(|v| v.color[3] = 0);
    let mat = m.material("needles");
    let count = (tall * 17.0) as i32;
    for k in 0..count {
        branch(&mut m, mat, seed, tall, k, count);
    }
    m
}
fn branch(m: &mut RawMesh, mat: u32, seed: u32, tall: f32, k: i32, count: i32) {
    let r = |k: i32, l: i32| rnd(k, l, seed);
    let t = (k as f32 + r(k, 0)) / count as f32;
    let (y, a) = ((0.13 + 0.86 * t) * tall, k as f32 * 2.399 + r(k, 1));
    let len = (0.27 * tall * (1.0 - t).powf(0.8) * st(-0.15, 0.10, t) + 0.12) * (0.72 + 0.5 * r(k, 2));
    let out = Vec3::new(a.cos(), 0.0, a.sin());
    let side = Vec3::new(-out.z, 0.0, out.x);
    let at = |q: f32| Vec3::Y * (y - 0.3 + len * q * (0.30 * t - 0.12) - len * 0.24 * q * q) + out * len * q;
    for i in 0..(len * 58.0) as i32 {
        let j = k * 400 + i;
        let q = 0.10 + 0.90 * r(j, 3).powf(0.75);
        let wide = (r(j, 4) - 0.5) * 2.0;
        let p = at(q) + side * wide * len * 0.30 * (1.0 - q * 0.75) + Vec3::Y * (r(j, 5) - 0.7) * 0.10;
        let dir = (out * (0.6 + 0.4 * q) + side * wide * 0.9 + Vec3::Y * (0.35 - 0.9 * r(j, 6))).normalize();
        let (l, w) = (0.17 + 0.13 * r(j, 7), 0.030 + 0.016 * r(j, 8));
        let across = dir.cross(Vec3::Y).normalize_or(Vec3::X) * w;
        let nrm = (Vec3::Y * 0.75 + out * 0.6 + dir * 0.2).normalize();
        let from = m.vertices.len() as u32;
        let c = |s: f32| [(0.30 + 0.70 * q) * s, 0.0, r(j, 9), STILL + SWAY * q];
        m.vertices.extend([
            vert(p - across * 0.5, nrm, c(0.8)),
            vert(p + across * 0.5, nrm, c(0.8)),
            vert(p + dir * l * 0.6 + across * 0.7, nrm, c(1.0)),
            vert(p + dir * l - Vec3::Y * 0.03, nrm, c(1.0)),
            vert(p + dir * l * 0.6 - across * 0.7, nrm, c(1.0)),
        ]);
        m.indices.extend([0, 1, 2, 0, 2, 4, 4, 2, 3].map(|i| from + i));
        m.tri_material.extend([mat; 3]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_asset::Vertex;

    fn part<'a>(m: &'a RawMesh, name: &str) -> Vec<&'a Vertex> {
        let mat = m.materials.iter().position(|n| n == name).unwrap() as u32;
        let all = m.indices.chunks_exact(3).zip(&m.tri_material).filter(|t| *t.1 == mat);
        all.flat_map(|t| t.0).map(|i| &m.vertices[*i as usize]).collect()
    }
    #[test]
    fn a_gust_leaves_the_crown_on_its_trunk() {
        let m = tree(1, 9.5);
        assert!(part(&m, "bark").iter().all(|v| v.color[3] == 0), "the wind does not move the trunk");
        let needles = part(&m, "needles");
        let most = needles.iter().map(|v| v.color[3]).max().unwrap();
        assert!((20..32).contains(&most), "a tip moves by about a decimetre: {most}");
        assert!(needles.iter().all(|v| v.color[3] >= 3), "every needle moves a little");
    }
}
