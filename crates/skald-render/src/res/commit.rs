//! Tabellen der Netze und Materialien auf der Karte. Beim Laden baut `commit` alles auf einmal, im laufenden Spiel
//! ändert `sync` nur die Zeilen, die ein Hintergrund-Thread erneuert hat, und wartet dabei auf nichts.
use super::{GpuMesh, Resources, material::blows};
use crate::gpu_types::{MaterialGpu, MeshGpu};
use anyhow::{Context, Result};
use skald_gpu::{Buffer, Cmd, vk};

/// Platz für so viele Zeilen gibt es mindestens
const ROWS: usize = 4096;

impl Resources {
    /// Was ohne Hintergrund-Thread geladen wurde, fertig machen: Raytracing-Netze und Materialnummern.
    pub fn commit(&mut self) -> Result<()> {
        if self.dirty {
            for i in 0..self.meshes.len() {
                let new = self.clear(self.meshes[i].material_names.iter());
                let m = &mut self.meshes[i];
                // Aus Stein wurde Glas oder umgekehrt: Der Strahl muss andere Dreiecke nachsehen
                if std::mem::replace(&mut m.clear, new) != new
                    && let Some(b) = m.blas.take()
                {
                    self.gpu.destroy_accel(b);
                }
            }
            self.trace_meshes()?;
            for i in 0..self.meshes.len() {
                if self.meshes[i].buf.is_some() && !self.meshes[i].linked {
                    self.meshes[i].cut = self.cut(&self.meshes[i].material_names);
                    self.meshes[i].blows = blows(&self.flags(&self.meshes[i].material_names));
                    self.meshes[i].flesh = self.flesh(&self.meshes[i].material_names);
                    self.write_materials(&self.meshes[i])?;
                    self.meshes[i].linked = true;
                }
            }
            // Erst jetzt: Scheitert ein Schritt, versucht es das nächste Bild noch einmal
            self.dirty = false;
        }
        if self.space(self.mesh_buf.as_ref(), self.meshes.len(), size_of::<MeshGpu>()) {
            let b = self.table("meshes", self.meshes.len(), size_of::<MeshGpu>())?;
            self.mesh_buf.replace(b).into_iter().for_each(|o| self.gpu.destroy_buffer(o));
            self.rows = (0..self.meshes.len() as u32).collect();
        }
        if self.space(self.material_buf.as_ref(), self.materials.len(), size_of::<MaterialGpu>()) {
            let b = self.table("materials", self.materials.len(), size_of::<MaterialGpu>())?;
            self.material_buf.replace(b).into_iter().for_each(|o| self.gpu.destroy_buffer(o));
            self.new_materials = true;
        }
        Ok(())
    }
    /// Fehlt der Tabelle Platz?
    fn space(&self, b: Option<&Buffer>, n: usize, size: usize) -> bool {
        b.is_none_or(|b| b.size < (n * size) as u64)
    }
    fn table(&self, name: &str, n: usize, size: usize) -> Result<Buffer> {
        self.gpu.gpu_buffer(name, (n.next_power_of_two().max(ROWS) * size) as u64)
    }

    /// Geänderte Zeilen am Anfang eines Bildes übertragen.
    pub fn sync(&mut self, cmd: &Cmd) {
        if self.rows.is_empty() && !self.new_materials {
            return;
        }
        let (Some(meshes), Some(mats)) = (&self.mesh_buf, &self.material_buf) else { return };
        cmd.barrier();
        self.rows.sort_unstable();
        self.rows.dedup();
        // Zusammenhängende Zeilen gehen in einem Stück
        let size = size_of::<MeshGpu>() as u64;
        for run in self.rows.chunk_by(|a, b| a + 1 == *b) {
            let t: Vec<MeshGpu> = run.iter().map(|i| self.meshes[*i as usize].gpu).collect();
            cmd.upload(meshes, run[0] as u64 * size, &t);
        }
        if self.new_materials {
            cmd.upload(mats, 0, &self.materials);
        }
        cmd.barrier();
        self.rows.clear();
        self.new_materials = false;
    }

    /// Raytracing-Netze für alles Unbewegte, das noch keines hat
    fn trace_meshes(&mut self) -> Result<()> {
        let todo: Vec<usize> = (0..self.meshes.len())
            .filter(|i| self.meshes[*i].blas.is_none() && self.meshes[*i].rt_tris > 0 && self.meshes[*i].skin == 0)
            .collect();
        let geos: Vec<_> =
            todo.iter().map(|i| self.meshes[*i].geo(!self.cut(&self.meshes[*i].material_names))).collect();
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
        if ids.is_empty() {
            return Ok(());
        }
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
