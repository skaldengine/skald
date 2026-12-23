//! Netze: ein Buffer je Netz mit Ecken, Clustern, Raytracing-Daten und Materialtabelle.
use super::{
    Reach, Resources,
    material::{CUTOUT, FLESH, blows},
    pack::Packed,
};
use crate::{Glow, gpu_types::MeshGpu};
use anyhow::{Context, Result};
use bytemuck::Zeroable;
use glam::Vec3;
use skald_asset::Mesh;
use skald_gpu::{Accel, BlasGeo, Buffer, Loader};
use std::{collections::HashMap, sync::Arc};

pub struct GpuMesh {
    pub name: String,
    pub gpu: MeshGpu,
    /// Fehlt, solange das Netz entladen ist
    pub buf: Option<Buffer>,
    pub skin: u64,
    /// Formziele: Platz je Ecke und alle Einträge
    pub morph_of: u64,
    pub morphs: u64,
    pub vertex_count: u32,
    pub rt_tris: u32,
    pub rt_all: u32,
    /// So viele Ecken braucht das nahe und das ferne Raytracing-Netz
    pub rt_need: [u32; 2],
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
    /// Was daran leuchtet, für Lampen aus Netzen
    pub glow: Option<Glow>,
    /// Hat Haare, die im Wind wehen
    pub blows: bool,
    /// Hat Haut, in der Licht wandert
    pub flesh: bool,
    /// Materialtabelle steht im Buffer. Sonst schreibt sie [`Resources::commit`]
    pub linked: bool,
    /// Stand der Materialnummern darin
    pub edition: u32,
    /// Wo welches Material sitzt, zum Nachladen der Texturen
    pub reach: Arc<Reach>,
}

/// Nummern der Materialien und ihre Schalter: Stand für einen Hintergrund-Thread
#[derive(Clone, Default)]
pub struct Names {
    ids: HashMap<String, u32>,
    edition: u32,
    flags: Vec<u32>,
    flesh: Vec<bool>,
    /// Leuchten und seine Maske
    shine: Vec<([f32; 3], f32)>,
}
impl Names {
    fn id(&self, mesh: &str, n: &String) -> Result<u32> {
        self.ids
            .get(n)
            .copied()
            .with_context(|| format!("mesh '{mesh}' needs material '{n}', which is missing in materials.toml"))
    }
}

impl GpuMesh {
    /// Aus Daten, die schon auf der Karte liegen. Seine Materialien bringt jedes Ding selbst mit
    pub(crate) fn bare(info: skald_asset::MeshInfo, gpu: MeshGpu) -> Self {
        Self {
            name: String::new(),
            gpu,
            buf: None,
            skin: 0,
            morph_of: 0,
            morphs: 0,
            vertex_count: 0,
            rt_tris: 0,
            rt_all: 0,
            rt_need: [0; 2],
            blas: None,
            center: info.center,
            radius: info.radius,
            min: info.min,
            max: info.max,
            material_names: vec![],
            tris: 0,
            cut: false,
            glow: None,
            blows: false,
            flesh: false,
            linked: true,
            edition: 0,
            reach: Default::default(),
            info,
        }
    }
    /// Fertig für die Karte, samt Materialtabelle und Raytracing-Netz. Läuft neben dem Spiel.
    pub fn ready(l: &mut Loader, name: &str, m: &Mesh, names: &Names) -> Result<Self> {
        let ids: Vec<u32> = m.info.materials.iter().map(|n| names.id(name, n)).collect::<Result<_>>()?;
        let p = Packed::new(m, &ids);
        let buf = l.buffer(name, &p.data)?;
        let mut g = p.mesh(name, m, buf);
        let flags: Vec<u32> = ids.iter().map(|i| names.flags[*i as usize]).collect();
        g.glow = Glow::new(m, |n| names.shine.get(*names.ids.get(n)? as usize).copied());
        (g.cut, g.blows) = (flags.iter().any(|f| f & CUTOUT != 0), blows(&flags));
        g.flesh = ids.iter().any(|i| names.flesh[*i as usize]);
        if g.rt_tris > 0 && g.skin == 0 {
            g.blas = Some(l.blas(&g.geo(!g.cut))?);
        }
        (g.linked, g.edition) = (true, names.edition);
        Ok(g)
    }
    /// Wegwerfen, sobald kein Bild es mehr braucht
    pub(crate) fn scrap(self, gpu: &skald_gpu::Gpu) {
        self.buf.into_iter().for_each(|b| gpu.destroy_buffer(b));
        self.blas.into_iter().for_each(|b| gpu.destroy_accel(b));
    }
    /// Raytracing-Geometrie des unbewegten Netzes
    pub(super) fn geo(&self, opaque: bool) -> BlasGeo {
        BlasGeo {
            vertices: self.gpu.verts,
            stride: size_of::<skald_asset::Vertex>() as u64,
            vertex_count: self.vertex_count,
            indices: self.gpu.rt_idx,
            tris: self.rt_tris,
            opaque,
        }
    }
}

impl Resources {
    /// Netz ohne Namen und ohne eigene Materialien, siehe [`GpuMesh::bare`]
    pub(crate) fn put_bare(&mut self, new: GpuMesh) -> u32 {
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
        self.rows.push(id);
        id
    }
    pub(crate) fn drop_bare(&mut self, id: u32) {
        let empty = GpuMesh::bare(Default::default(), MeshGpu::zeroed());
        std::mem::replace(&mut self.meshes[id as usize], empty).scrap(&self.gpu);
        self.holes.push(id);
        self.rows.push(id);
    }
    /// Netz laden oder ersetzen. Raytracing-Daten entstehen gesammelt in [`Self::commit`].
    pub fn mesh(&mut self, name: &str, m: &Mesh) -> Result<u32> {
        let p = Packed::new(m, &vec![0; m.info.materials.len()]);
        let buf = self.gpu.buffer_with(name, &p.data)?;
        self.dirty = true;
        let mut new = p.mesh(name, m, buf);
        let shine =
            |n: &str| self.materials.get(*self.material_ids.get(n)? as usize).map(|m| (m.emissive, m.glow_mask));
        new.glow = Glow::new(m, shine);
        Ok(self.put_mesh(name, new))
    }
    /// Für [`GpuMesh::ready`]
    pub fn names(&self) -> Names {
        Names {
            ids: self.material_ids.clone(),
            edition: self.edition,
            flags: self.materials.iter().map(|m| m.flags).collect(),
            flesh: self.materials.iter().map(|m| m.flags & FLESH != 0).collect(),
            shine: self.materials.iter().map(|m| (m.emissive, m.glow_mask)).collect(),
        }
    }
    /// Netz einsetzen, ein altes gleichen Namens geht. Rückgabe: seine Nummer
    pub fn put_mesh(&mut self, name: &str, mut new: GpuMesh) -> u32 {
        if new.linked && new.edition != self.edition {
            // Die Materialien haben sich geändert, während es entstand
            new.linked = false;
            self.dirty = true;
        }
        let id = match (self.mesh_ids.get(name).copied(), self.holes.is_empty()) {
            (Some(id), _) => {
                let old = std::mem::replace(&mut self.meshes[id as usize], new);
                old.buf.into_iter().for_each(|b| self.gpu.destroy_buffer(b));
                old.blas.into_iter().for_each(|b| self.gpu.destroy_accel(b));
                id
            }
            (None, false) => {
                let i = self.holes.pop().unwrap();
                self.meshes[i as usize] = new;
                i
            }
            (None, true) => {
                self.meshes.push(new);
                self.meshes.len() as u32 - 1
            }
        };
        self.mesh_ids.insert(name.into(), id);
        self.rows.push(id);
        id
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
        self.drop_skinned_of(id);
        self.holes.push(id);
        self.rows.push(id);
    }
}
