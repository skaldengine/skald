use super::RawMesh;
use glam::Vec3;
use std::f32::consts::FRAC_2_PI;

impl RawMesh {
    pub(super) fn cover(&self, size: Vec3) -> Vec<[f32; 2]> {
        let mut all = vec![[0.0f32; 2]; self.materials.len()];
        for (t, m) in self.indices.chunks_exact(3).zip(&self.tri_material) {
            let p = [0, 1, 2].map(|k| Vec3::from(self.vertices[t[k] as usize].pos));
            let way = 0.5 * (p[1] - p[0]).cross(p[2] - p[0]);
            let own = &mut all[*m as usize];
            own[0] += way.y.abs();
            own[1] += way.x.hypot(way.z) * FRAC_2_PI;
        }
        let most = [size.x * size.z, size.x.hypot(size.z) * size.y];
        all.iter_mut().flat_map(|c| c.iter_mut().zip(most)).for_each(|(c, most)| *c = c.min(most));
        all
    }
}
