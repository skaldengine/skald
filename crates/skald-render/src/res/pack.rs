//! Was von einem Netz immer auf der Karte liegt, in einem Buffer: Grobes, der Baum darüber, die Materialtabelle. Bei
//! Figuren alles.
use super::{
    GpuMesh,
    turf::{Turf, ball},
};
use crate::gpu_types::MeshGpu;
use skald_asset::Model;
use skald_gpu::Buffer;
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

pub(super) struct Packed {
    pub data: Vec<u8>,
    /// Beginn jedes Teils
    off: [u64; PARTS],
}
const PARTS: usize = 11;

impl Packed {
    /// `ids`: Nummern der Materialien, sie stehen am Ende
    pub fn new(m: &Model, ids: &[u32]) -> Self {
        let f = &m.figure;
        let root = if f.vertices.is_empty() { m.root.bytes() } else { bytemuck::cast_slice(&f.clusters).to_vec() };
        let parts: [&[u8]; PARTS] = [
            &root,
            bytemuck::cast_slice(&m.nodes),
            bytemuck::cast_slice(&f.vertices),
            bytemuck::cast_slice(&f.cluster_verts),
            bytemuck::cast_slice(&f.cluster_tris),
            bytemuck::cast_slice(&f.rt_indices),
            bytemuck::cast_slice(&f.rt_materials),
            bytemuck::cast_slice(&f.skin),
            bytemuck::cast_slice(ids),
            bytemuck::cast_slice(&f.morph_of),
            bytemuck::cast_slice(&f.morphs),
        ];
        let mut data = Vec::with_capacity(parts.iter().map(|p| p.len() + 64).sum::<usize>());
        let mut off = [0u64; PARTS];
        for (i, p) in parts.iter().enumerate() {
            data.resize(data.len().next_multiple_of(64), 0);
            off[i] = data.len() as u64;
            data.extend_from_slice(p);
        }
        // Dreiecke werden über das Wortende hinaus gelesen
        data.resize(data.len().next_multiple_of(16) + 16, 0);
        Self { data, off }
    }
    /// Das Netz, dessen Daten in `buf` liegen
    pub fn mesh(&self, name: &str, m: Model, buf: Buffer) -> GpuMesh {
        static KEYS: AtomicU64 = AtomicU64::new(1);
        let at = |i: usize| buf.addr + self.off[i];
        let (i, f) = (&m.info, &m.figure);
        let figure = !f.vertices.is_empty();
        let own = |k: usize| if figure { at(k) } else { 0 };
        let gpu = MeshGpu {
            clusters: at(0),
            data: at(0),
            nodes: at(1),
            verts: own(2),
            cverts: own(3),
            ctris: own(4),
            rt_idx: own(5),
            rt_mat: own(6),
            materials: at(8),
            sphere: [i.center.x, i.center.y, i.center.z, i.radius],
            grid_min: m.grid.min.into(),
            grid: m.grid.step,
            page_first: 0,
            page_count: m.pages.len() as u32,
            node_count: m.nodes.len() as u32,
            rt_error: i.rt_error,
        };
        let need = |i: &[u32]| i.iter().max().map_or(0, |v| v + 1);
        let far = m.info.rt_far as usize * 3;
        // Ohne ein fernes Netz ist alles das nahe
        let near = if far > 0 { far / 3 } else { f.rt_materials.len() };
        let slots = if figure { i.materials.len() } else { 0 };
        GpuMesh {
            name: name.into(),
            key: KEYS.fetch_add(1, Ordering::Relaxed),
            gpu,
            skin: own(7),
            morph_of: own(9),
            morphs: own(10),
            buf: Some(buf),
            vertex_count: f.vertices.len() as u32,
            rt_all: (f.rt_indices.len() / 3) as u32,
            rt_need: [need(&f.rt_indices[..far]), need(&f.rt_indices[far..])],
            depth: m.depth,
            info: i.clone(),
            center: i.center,
            radius: i.radius,
            min: i.min,
            max: i.max,
            material_names: i.materials.clone(),
            tris: i.source_tris,
            cut: false,
            clear: Default::default(),
            glow: None,
            blows: false,
            flesh: false,
            turf: Turf::new(f, near),
            balls: (0..slots as u32).map(|s| ball(f, near, s)).collect(),
            linked: false,
            edition: 0,
            reach: Arc::new(m.reach.clone()),
            rays: (0..m.parts.len()).map(|_| Default::default()).collect(),
            fixed: vec![],
            blas: None,
            model: (!figure).then(|| Arc::new(m.slim())),
        }
    }
}
