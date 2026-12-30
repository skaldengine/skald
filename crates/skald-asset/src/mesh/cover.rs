use super::{Leaves, RawMesh, Vertex};
use glam::{Vec2, Vec3};
use std::f32::consts::FRAC_2_PI;

const SPOTS: usize = 64;
const LARGE: f32 = 4.0;
const STEP: Vec2 = Vec2::new(0.754_877_7, 0.569_840_3);

impl RawMesh {
    pub(super) fn cover(&self, size: Vec3) -> Vec<Leaves> {
        let most = [size.x * size.z, size.x.hypot(size.z) * size.y];
        (0..self.materials.len() as u32).map(|m| self.leaves(m, most, size.max_element() <= LARGE)).collect()
    }
    fn leaves(&self, material: u32, most: [f32; 2], small: bool) -> Leaves {
        let own = self.indices.chunks_exact(3).zip(&self.tri_material).filter(|(_, m)| **m == material);
        let all: Vec<([&Vertex; 3], f32)> = own
            .map(|(t, _)| {
                let v = [0, 1, 2].map(|k| &self.vertices[t[k] as usize]);
                (v, way(v).length())
            })
            .collect();
        let area = all.iter().map(|t| t.1).sum::<f32>();
        if area <= 0.0 {
            return Leaves::default();
        }
        let (mut hides, mut color) = ([0.0f32; 2], [0.0f32; 2]);
        for (v, own) in &all {
            let way = way(*v);
            hides[0] += way.y.abs();
            hides[1] += way.x.hypot(way.z) * FRAC_2_PI;
            for (c, k) in color.iter_mut().zip([0, 2]) {
                *c += v.iter().map(|v| v.color[k] as f32).sum::<f32>() / (3.0 * 255.0) * own / area;
            }
        }
        let hides = [0, 1].map(|k| hides[k].min(most[k]));
        Leaves { hides, ao: color[0], tone: color[1], spots: if small { spots(&all, area) } else { vec![] } }
    }
}
fn way(v: [&Vertex; 3]) -> Vec3 {
    let p = v.map(|v| Vec3::from(v.pos));
    0.5 * (p[1] - p[0]).cross(p[2] - p[0])
}
fn spots(all: &[([&Vertex; 3], f32)], area: f32) -> Vec<[u16; 2]> {
    let (mut at, mut below) = (0, 0.0);
    let one = |k: usize| {
        let want = (k as f32 + 0.5) / SPOTS as f32 * area;
        while at + 1 < all.len() && below + all[at].1 < want {
            below += all[at].1;
            at += 1;
        }
        let mut q = (STEP * (k + 1) as f32).fract();
        if q.x + q.y > 1.0 {
            q = Vec2::ONE - q;
        }
        let uv = all[at].0.map(|v| Vec2::from(v.uv));
        let p = uv[0] + (uv[1] - uv[0]) * q.x + (uv[2] - uv[0]) * q.y;
        (p - p.floor()).to_array().map(|x| (x * 65535.0) as u16)
    };
    (0..SPOTS).map(one).collect()
}
