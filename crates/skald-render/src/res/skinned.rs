//! Verformbare Figuren: Knochen und Raytracing-Netze jeder einzelnen.
use super::Resources;
use anyhow::{Result, ensure};
use skald_gpu::{Accel, BlasGeo};

/// Verformbare Figur. Ihre Ecken liegen jedes Bild woanders im gemeinsamen Speicher `pool`.
pub struct Skinned {
    pub mesh: u32,
    /// Raytracing-Netze: grob für die Ferne, fein erst, wenn die Figur einmal nah war
    pub far: Accel,
    pub near: Option<Accel>,
    /// Schon gebaut: grob, fein
    pub built: [bool; 2],
    pub bones: Vec<[[f32; 4]; 3]>,
    pub prev: Vec<[[f32; 4]; 3]>,
    pub fresh: bool,
}
/// Platz für verformte Ecken aller Figuren eines Bildes
pub const POOL: u64 = 5_000_000;

impl Resources {
    /// Verformbare Instanz eines Netzes anlegen.
    pub fn add_skinned(&mut self, mesh: u32, bones: usize) -> Result<u32> {
        ensure!(self.meshes[mesh as usize].skin != 0, "mesh '{}' has no skeleton", self.meshes[mesh as usize].name);
        if self.pool.is_none() {
            self.pool = Some(self.gpu.gpu_buffer("characters", POOL * 32)?);
        }
        let far = self.gpu.dynamic_blas(&self.skin_geo(mesh, true, 0))?;
        let id = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]];
        self.skinned.push(Skinned {
            mesh,
            far,
            near: None,
            built: [false; 2],
            bones: vec![id; bones],
            prev: vec![id; bones],
            fresh: true,
        });
        Ok(self.skinned.len() as u32 - 1)
    }
    /// Raytracing-Geometrie einer Figur, deren Ecken bei `at` liegen
    pub fn skin_geo(&self, mesh: u32, far: bool, at: u64) -> BlasGeo {
        let m = &self.meshes[mesh as usize];
        let first = m.info.rt_far;
        let (skip, tris) = if far { (first, m.rt_all - first) } else { (0, first) };
        BlasGeo {
            vertices: at + self.pool.as_ref().map_or(0, |p| p.addr),
            stride: 32,
            vertex_count: m.vertex_count,
            indices: m.gpu.rt_idx + skip as u64 * 12,
            tris,
            opaque: true,
        }
    }

    /// Alle verformbaren Instanzen wegwerfen, z. B. weil ihr Netz ausgetauscht wurde.
    pub fn drop_skinned(&mut self) {
        for s in self.skinned.drain(..) {
            self.gpu.destroy_accel(s.far);
            s.near.into_iter().for_each(|b| self.gpu.destroy_accel(b));
        }
    }
}
