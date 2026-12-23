//! Höhlen, Bögen und Überhänge: Netze, die wie der Boden daneben aussehen. Es sind wenige, sie liegen immer auf der
//! Karte.
use super::pack;
use crate::{
    gpu_types::MeshGpu,
    res::{GpuMesh, Resources},
    view::{I_LAND, I_TERRAIN, Instance},
};
use anyhow::Result;
use bytemuck::Zeroable;
use glam::{Mat4, Vec3};
use skald_asset::{MeshInfo, Vertex};
use skald_gpu::{BlasGeo, Gpu, Loader};
use skald_land::{Land, Shell, tile::bunches};
use std::sync::Arc;

/// Kleiner als dieser Anteil ihrer Entfernung zeichnet sie niemand mehr. Dann sind sie rund zehn Bildpunkte breit: Mehr
/// wäre zu sehen, wenn sie auf einmal kommen und gehen
const SMALL: f32 = 0.004;

pub struct Rocks {
    /// Netz, Mitte und Halbmesser
    all: Vec<(u32, Vec3, f32)>,
}
impl Rocks {
    pub fn new(gpu: &Arc<Gpu>, res: &mut Resources, land: &Land, shells: &[Shell]) -> Result<Self> {
        let mut all = vec![];
        if shells.iter().all(|s| s.tris.is_empty()) {
            return Ok(Self { all });
        }
        let mut l = Loader::new(gpu)?;
        l.what = "land".into();
        let mut made = vec![];
        for (v, s) in land.volumes.iter().zip(shells).filter(|s| !s.1.tris.is_empty()) {
            let topo = bunches(&s.points, &s.tris);
            let (data, shape, tris, [nodes, depth]) = pack::body(&s.points, &land.skin(v, s), &topo);
            let buf = l.buffer("land cave", &data)?;
            let (lo, hi) = s.points.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
            let (center, radius) = ((lo + hi) * 0.5, lo.distance(hi) * 0.5);
            let base = buf.addr;
            let g = MeshGpu {
                verts: base,
                clusters: base + shape.clusters,
                data: base + shape.clusters,
                nodes: base + shape.nodes,
                cverts: base + tris.off[0],
                ctris: base + tris.off[1],
                rt_idx: base + tris.off[2],
                rt_mat: base + tris.off[3],
                materials: base + tris.off[3],
                sphere: [center.x, center.y, center.z, radius],
                node_count: nodes,
                ..MeshGpu::zeroed()
            };
            let info = MeshInfo::ground(center, radius, [lo, hi], 0.0);
            let mut m = GpuMesh::bare(info, g);
            m.buf = Some(buf);
            (m.vertex_count, m.rt_all, m.tris) = (s.points.len() as u32, tris.rt, topo.tris.len());
            m.depth = depth;
            made.push((m, center, radius));
        }
        let geo = |m: &GpuMesh| BlasGeo {
            vertices: m.gpu.verts,
            stride: size_of::<Vertex>() as u64,
            vertex_count: m.vertex_count,
            indices: m.gpu.rt_idx,
            tris: m.rt_all,
            once: false,
            opaque: true,
        };
        let blas = l.blas(&made.iter().map(|m| geo(&m.0)).collect::<Vec<_>>())?;
        for ((mut m, center, radius), b) in made.into_iter().zip(blas) {
            m.blas = Some(b);
            all.push((res.put_bare(m), center, radius));
        }
        Ok(Self { all })
    }
    pub fn show(&self, eye: Vec3, out: &mut Vec<Instance>) {
        for (m, ..) in self.all.iter().filter(|a| a.2 / (a.1.distance(eye) - a.2).max(1.0) > SMALL) {
            let mut i = Instance::new(*m, Mat4::IDENTITY);
            i.flags = I_TERRAIN | I_LAND;
            // Diese Netze haben nur eine Gestalt
            i.tint = [1e8, 2e8, 0.0, 0.0];
            out.push(i);
        }
    }
    pub fn free(self, res: &mut Resources) {
        self.all.iter().for_each(|a| res.drop_bare(a.0));
    }
}
