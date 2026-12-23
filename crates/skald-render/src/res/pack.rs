//! Ein Netz für die Karte zusammenlegen: alle Teile hintereinander in einen Buffer, dazu die Adressen darin.
use super::{GpuMesh, Reach};
use crate::gpu_types::{ChunkGpu, MeshGpu};
use glam::Vec3;
use skald_asset::{Cluster, Mesh};
use skald_gpu::Buffer;

pub(super) struct Packed {
    pub data: Vec<u8>,
    /// Beginn der zehn Teile und der Materialtabelle
    off: [u64; 10],
    materials: u64,
    chunks: u32,
}
impl Packed {
    /// `ids`: Nummern der Materialien, sie stehen am Ende
    pub fn new(m: &Mesh, ids: &[u32]) -> Self {
        let chunks = chunks(&m.clusters);
        let parts: [&[u8]; 10] = [
            bytemuck::cast_slice(&m.vertices),
            bytemuck::cast_slice(&m.clusters),
            bytemuck::cast_slice(&m.cluster_verts),
            bytemuck::cast_slice(&m.cluster_tris),
            bytemuck::cast_slice(&m.rt_indices),
            bytemuck::cast_slice(&m.rt_materials),
            bytemuck::cast_slice(&chunks),
            bytemuck::cast_slice(&m.skin),
            bytemuck::cast_slice(&m.morph_of),
            bytemuck::cast_slice(&m.morphs),
        ];
        let mut data = Vec::with_capacity(parts.iter().map(|p| p.len() + 64).sum::<usize>() + ids.len() * 4 + 4);
        let mut off = [0u64; 10];
        for (i, p) in parts.iter().enumerate() {
            data.resize(data.len().next_multiple_of(64), 0);
            off[i] = data.len() as u64;
            data.extend_from_slice(p);
        }
        data.resize(data.len().next_multiple_of(64), 0);
        let materials = data.len() as u64;
        data.extend_from_slice(bytemuck::cast_slice(ids));
        if ids.is_empty() {
            data.extend([0; 4]);
        }
        Self { data, off, materials, chunks: chunks.len() as u32 }
    }
    /// Das Netz, dessen Daten in `buf` liegen
    pub fn mesh(&self, name: &str, m: &Mesh, buf: Buffer) -> GpuMesh {
        let at = |i: usize| buf.addr + self.off[i];
        let gpu = MeshGpu {
            verts: at(0),
            clusters: at(1),
            cverts: at(2),
            ctris: at(3),
            rt_idx: at(4),
            rt_mat: at(5),
            chunks: at(6),
            materials: buf.addr + self.materials,
            sphere: [m.info.center.x, m.info.center.y, m.info.center.z, m.info.radius],
            cluster_count: m.clusters.len() as u32,
            chunk_count: self.chunks,
            rt_error: m.info.rt_error,
            pad: 0,
        };
        let need = |i: &[u32]| i.iter().max().map_or(0, |v| v + 1);
        let far = m.info.rt_far as usize * 3;
        GpuMesh {
            name: name.into(),
            gpu,
            skin: if m.skin.is_empty() { 0 } else { at(7) },
            morph_of: at(8),
            morphs: at(9),
            buf: Some(buf),
            vertex_count: m.vertices.len() as u32,
            rt_tris: if m.info.rt_far > 0 { m.info.rt_far } else { (m.rt_indices.len() / 3) as u32 },
            rt_all: (m.rt_indices.len() / 3) as u32,
            rt_need: [need(&m.rt_indices[..far]), need(&m.rt_indices[far..])],
            info: m.info.clone(),
            blas: None,
            center: m.info.center,
            radius: m.info.radius,
            min: m.info.min,
            max: m.info.max,
            material_names: m.info.materials.clone(),
            tris: m.info.source_tris,
            cut: false,
            clear: Default::default(),
            glow: None,
            blows: false,
            flesh: false,
            linked: false,
            edition: 0,
            reach: Reach::new(m).into(),
        }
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
