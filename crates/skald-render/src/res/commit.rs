//! Abschluss des Ladens: Raytracing-Netze bauen, Materialien zuordnen, Tabellen hochladen.
use super::{GpuMesh, Resources};
use crate::gpu_types::MeshGpu;
use anyhow::{Context, Result};
use skald_gpu::{BlasGeo, vk};

impl Resources {
    /// Nach dem Laden: Raytracing-Netze bauen und Tabellen hochladen.
    pub fn commit(&mut self) -> Result<()> {
        if !self.dirty {
            return Ok(());
        }
        self.trace_meshes()?;
        for i in 0..self.meshes.len() {
            if self.meshes[i].buf.is_some() {
                self.meshes[i].cut = self.cut(&self.meshes[i].material_names);
                self.write_materials(&self.meshes[i])?;
            }
        }
        let table: Vec<MeshGpu> = self.meshes.iter().map(|m| m.gpu).collect();
        let mb = self.gpu.buffer_with("meshes", &table)?;
        let tb = self.gpu.buffer_with("materials", &self.materials)?;
        for o in [self.mesh_buf.replace(mb), self.material_buf.replace(tb)].into_iter().flatten() {
            self.gpu.destroy_buffer(o);
        }
        // Erst jetzt: Scheitert ein Schritt, versucht es das nächste Bild noch einmal
        self.dirty = false;
        Ok(())
    }

    /// Raytracing-Netze für alles Unbewegte, das noch keines hat
    fn trace_meshes(&mut self) -> Result<()> {
        let todo: Vec<usize> = (0..self.meshes.len())
            .filter(|i| self.meshes[*i].blas.is_none() && self.meshes[*i].rt_tris > 0 && self.meshes[*i].skin == 0)
            .collect();
        let geo = |i: &usize| {
            let m = &self.meshes[*i];
            BlasGeo {
                vertices: m.gpu.verts,
                stride: size_of::<skald_asset::Vertex>() as u64,
                vertex_count: m.vertex_count,
                indices: m.gpu.rt_idx,
                tris: m.rt_tris,
                opaque: !self.cut(&m.material_names),
            }
        };
        let geos: Vec<_> = todo.iter().map(geo).collect();
        for (i, b) in todo.iter().zip(self.gpu.build_blas(&geos)?) {
            self.meshes[*i].blas = Some(b);
        }
        Ok(())
    }

    /// Nummern der Materialien an das Ende des Netzes schreiben.
    fn write_materials(&self, m: &GpuMesh) -> Result<()> {
        let Some(buf) = &m.buf else { return Ok(()) };
        let ids: Vec<u32> = m
            .material_names
            .iter()
            .map(|n| {
                self.material_ids.get(n).copied().with_context(|| {
                    format!("mesh '{}' needs material '{n}', which is missing in materials.toml", m.name)
                })
            })
            .collect::<Result<_>>()?;
        let s = self.gpu.buffer_with("mat table", &ids)?;
        let (src, dst, off) = (s.raw, buf.raw, m.gpu.materials - buf.addr);
        self.gpu.immediate(|d, c| unsafe {
            d.cmd_copy_buffer(
                c,
                src,
                dst,
                &[vk::BufferCopy { src_offset: 0, dst_offset: off, size: ids.len() as u64 * 4 }],
            )
        })?;
        self.gpu.destroy_buffer(s);
        Ok(())
    }
}
