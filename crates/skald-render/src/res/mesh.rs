//! Netze: ein Buffer je Netz mit Ecken, Clustern, Raytracing-Daten und Materialtabelle.
use super::Resources;
use crate::gpu_types::{ChunkGpu, MeshGpu};
use anyhow::Result;
use bytemuck::Zeroable;
use glam::Vec3;
use skald_asset::{Cluster, Mesh};
use skald_gpu::{Accel, Buffer};

pub struct GpuMesh {
    pub name: String,
    pub gpu: MeshGpu,
    /// Fehlt, solange das Netz entladen ist
    pub buf: Option<Buffer>,
    pub skin: u64,
    pub vertex_count: u32,
    pub rt_tris: u32,
    pub rt_all: u32,
    pub info: skald_asset::MeshInfo,
    pub blas: Option<Accel>,
    pub center: Vec3,
    pub radius: f32,
    pub min: Vec3,
    pub max: Vec3,
    pub material_names: Vec<String>,
    pub tris: usize,
    /// Hat ausgeschnittene Blätter
    pub cut: bool,
}

impl Resources {
    /// Netz laden oder ersetzen. Raytracing-Daten entstehen gesammelt in [`Self::commit`].
    pub fn mesh(&mut self, name: &str, m: &Mesh) -> Result<u32> {
        let new = self.upload(name, m)?;
        self.dirty = true;
        if let Some(&id) = self.mesh_ids.get(name) {
            let old = std::mem::replace(&mut self.meshes[id as usize], new);
            old.buf.into_iter().for_each(|b| self.gpu.destroy_buffer(b));
            if let Some(b) = old.blas {
                self.gpu.destroy_accel(b);
            }
            return Ok(id);
        }
        let id = match self.holes.pop() {
            Some(i) => {
                self.meshes[i as usize] = new;
                i
            }
            None => {
                self.meshes.push(new);
                self.meshes.len() as u32 - 1
            }
        };
        self.mesh_ids.insert(name.into(), id);
        Ok(id)
    }

    fn upload(&self, name: &str, m: &Mesh) -> Result<GpuMesh> {
        let chunks = chunks(&m.clusters);
        let parts: [&[u8]; 8] = [
            bytemuck::cast_slice(&m.vertices),
            bytemuck::cast_slice(&m.clusters),
            bytemuck::cast_slice(&m.cluster_verts),
            bytemuck::cast_slice(&m.cluster_tris),
            bytemuck::cast_slice(&m.rt_indices),
            bytemuck::cast_slice(&m.rt_materials),
            bytemuck::cast_slice(&chunks),
            bytemuck::cast_slice(&m.skin),
        ];
        let mut data = vec![];
        let mut off = [0u64; 8];
        for (i, p) in parts.iter().enumerate() {
            data.resize(data.len().next_multiple_of(64), 0);
            off[i] = data.len() as u64;
            data.extend_from_slice(p);
        }
        // Platz für die Material-Tabelle am Ende
        data.resize(data.len().next_multiple_of(64), 0);
        let mat_off = data.len() as u64;
        data.resize(data.len() + m.info.materials.len().max(1) * 4, 0);
        let buf = self.gpu.buffer_with(name, &data)?;
        let a = buf.addr;
        let g = MeshGpu {
            verts: a + off[0],
            clusters: a + off[1],
            cverts: a + off[2],
            ctris: a + off[3],
            rt_idx: a + off[4],
            rt_mat: a + off[5],
            chunks: a + off[6],
            materials: a + mat_off,
            sphere: [m.info.center.x, m.info.center.y, m.info.center.z, m.info.radius],
            cluster_count: m.clusters.len() as u32,
            chunk_count: chunks.len() as u32,
            rt_error: m.info.rt_error,
            pad: 0,
        };
        Ok(GpuMesh {
            name: name.into(),
            gpu: g,
            buf: Some(buf),
            skin: if m.skin.is_empty() { 0 } else { a + off[7] },
            vertex_count: m.vertices.len() as u32,
            rt_tris: if m.info.rt_far > 0 { m.info.rt_far } else { (m.rt_indices.len() / 3) as u32 },
            rt_all: (m.rt_indices.len() / 3) as u32,
            info: m.info.clone(),
            blas: None,
            center: m.info.center,
            radius: m.info.radius,
            min: m.info.min,
            max: m.info.max,
            material_names: m.info.materials.clone(),
            tris: m.info.source_tris,
            cut: false,
        })
    }

    /// Netz von der Karte nehmen. Seine Nummer bleibt frei für ein späteres.
    pub fn drop_mesh(&mut self, name: &str) {
        let Some(id) = self.mesh_ids.remove(name) else { return };
        let m = &mut self.meshes[id as usize];
        if let Some(b) = m.blas.take() {
            self.gpu.destroy_accel(b);
        }
        if let Some(b) = m.buf.take() {
            self.gpu.destroy_buffer(b);
        }
        (m.gpu, m.skin, m.rt_tris, m.rt_all) = (MeshGpu::zeroed(), 0, 0, 0);
        m.material_names.clear();
        self.holes.push(id);
        self.dirty = true;
    }
}

/// Je 64 Cluster zu einem Brocken zusammenfassen, der sich als Ganzes prüfen lässt.
fn chunks(clusters: &[Cluster]) -> Vec<ChunkGpu> {
    let mut chunks = vec![];
    for (k, c) in clusters.chunks(64).enumerate() {
        let mut center = Vec3::ZERO;
        for x in c {
            center += Vec3::from_slice(&x.sphere[..3]) / c.len() as f32;
        }
        // Fehlerkugeln gehören dazu, sonst wäre die Vorauswahl nicht sicher
        let r = c
            .iter()
            .flat_map(|x| [x.sphere, x.lod_sphere, x.parent_sphere])
            .map(|s| center.distance(Vec3::from_slice(&s[..3])) + s[3])
            .fold(0.0, f32::max);
        chunks.push(ChunkGpu {
            sphere: [center.x, center.y, center.z, r],
            min_error: c.iter().map(|x| x.lod_error).fold(f32::MAX, f32::min),
            max_parent: c.iter().map(|x| x.parent_error).fold(0.0, f32::max),
            first: k as u32 * 64,
            count: c.len() as u32,
        });
    }
    chunks
}
