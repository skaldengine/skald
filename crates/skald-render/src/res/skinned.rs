//! Verformbare Figuren: Knochen und Raytracing-Netze jeder einzelnen.
use super::{Resources, face::Face};
use anyhow::{Result, ensure};
use glam::{Quat, Vec3};
use skald_gpu::{Accel, BlasGeo};

/// Verformbare Figur. Ihre Ecken liegen jedes Bild woanders im gemeinsamen Speicher `pool`.
pub struct Skinned {
    pub mesh: u32,
    /// Raytracing-Netze: grob für die Ferne, fein erst, wenn die Figur einmal nah war
    pub far: Option<Accel>,
    pub near: Option<Accel>,
    /// Schon gebaut: grob, fein
    pub built: [bool; 2],
    pub bones: Vec<[[f32; 4]; 3]>,
    pub prev: Vec<[[f32; 4]; 3]>,
    pub fresh: bool,
    /// Nur bei Netzen mit Formzielen oder wenn das Spiel ein Gesicht vorgibt
    pub face: Option<Face>,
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
        let m = &self.meshes[mesh as usize];
        let face = m.info.morph.as_ref().map(|_| Face::new(&self.gpu, m)).transpose()?;
        let id = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]];
        let new = Skinned {
            mesh,
            far: Some(far),
            near: None,
            built: [false; 2],
            bones: vec![id; bones],
            prev: vec![id; bones],
            fresh: true,
            face,
        };
        // Plätze weggeworfener Figuren wieder benutzen
        let i = self.skinned.iter().position(|s| s.far.is_none()).unwrap_or(self.skinned.len());
        if i == self.skinned.len() {
            self.skinned.push(new);
        } else {
            self.skinned[i] = new;
        }
        Ok(i as u32)
    }
    /// Merkposten aller Figuren nach einem nahtlosen Szenenwechsel verschieben. Ihre Raytracing-Netze liegen in der
    /// Welt und müssen neu gebaut werden.
    pub fn shift_skinned(&mut self, by: Vec3) {
        for s in &mut self.skinned {
            s.built = [false; 2];
            s.prev.iter_mut().for_each(|b| {
                let d = Quat::from_xyzw(by.x, by.y, by.z, 0.0) * Quat::from_array(b[0]);
                b[1].iter_mut().zip(d.to_array()).for_each(|(a, d)| *a += d * 0.5);
            });
        }
    }
    /// Figuren mit diesem Netz wegwerfen, weil es von der Karte geht. Ihre Nummern werden frei.
    pub(super) fn drop_skinned_of(&mut self, mesh: u32) {
        for s in self.skinned.iter_mut().filter(|s| s.mesh == mesh) {
            s.mesh = u32::MAX;
            s.face.take().into_iter().for_each(|mut f| f.free(&self.gpu));
            s.far.take().into_iter().chain(s.near.take()).for_each(|b| self.gpu.destroy_accel(b));
        }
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
            opaque: !m.cut,
            once: m.clear.kinds != 0,
        }
    }

    /// Alle verformbaren Instanzen wegwerfen, z. B. weil ihr Netz ausgetauscht wurde.
    pub fn drop_skinned(&mut self) {
        for mut s in self.skinned.drain(..) {
            s.face.take().into_iter().for_each(|mut f| f.free(&self.gpu));
            s.far.into_iter().chain(s.near).for_each(|b| self.gpu.destroy_accel(b));
        }
    }
}
