//! Netze: ein Buffer je Netz für alles, was immer da ist, dazu Seiten und Strahlenteile nach Bedarf.
use super::{
    Resources,
    clear::Clear,
    flags::{CUTOUT, FLESH, blows},
    pack::Packed,
    stream::{RayGpu, Slot, rays::fixed},
    turf::Turf,
};
use crate::{Glow, gpu_types::MeshGpu};
use anyhow::{Context, Result};
use bytemuck::Zeroable;
use glam::Vec3;
use skald_asset::{Model, Reach};
use skald_gpu::{Accel, Buffer, Loader};
use std::{collections::HashMap, sync::Arc};

pub struct GpuMesh {
    pub name: String,
    /// Kennung: Dasselbe Netz neu geladen ist ein anderes
    pub key: u64,
    pub gpu: MeshGpu,
    /// Fehlt, solange das Netz entladen ist
    pub buf: Option<Buffer>,
    pub skin: u64,
    /// Formziele: Platz je Ecke und alle Einträge
    pub morph_of: u64,
    pub morphs: u64,
    pub vertex_count: u32,
    /// Dreiecke für Strahlen, nur Figuren
    pub rt_all: u32,
    /// So viele Ecken braucht das nahe und das ferne Raytracing-Netz
    pub rt_need: [u32; 2],
    /// Stufen des Baums, siehe [`Model::depth`]
    pub depth: u32,
    pub info: skald_asset::MeshInfo,
    pub center: Vec3,
    pub radius: f32,
    pub min: Vec3,
    pub max: Vec3,
    pub material_names: Vec<String>,
    pub tris: usize,
    /// Hat ausgeschnittene Blätter
    pub cut: bool,
    /// Was daran durchsichtig ist
    pub clear: Clear,
    /// Was daran leuchtet, für Lampen aus Netzen
    pub glow: Option<Glow>,
    /// Hat Haare, die im Wind wehen
    pub blows: bool,
    /// Hat Haut, in der Licht wandert
    pub flesh: bool,
    /// Nur Figuren: Worauf Haare wachsen können, und je Material die Kugel, die sich an seine Fläche schmiegt
    pub turf: Turf,
    pub balls: Vec<[f32; 4]>,
    /// Materialtabelle steht im Buffer. Sonst schreibt sie [`Resources::commit`]
    pub linked: bool,
    /// Stand der Materialnummern darin
    pub edition: u32,
    /// Wo welches Material sitzt, zum Nachladen der Texturen
    pub reach: Arc<Reach>,
    /// Die Datei dahinter, aus der Seiten und Strahlenteile kommen. Figuren sind immer ganz da
    pub model: Option<Arc<Model>>,
    /// Zu jedem Strahlenteil des Netzes, ob es da ist
    pub rays: Vec<Slot>,
    /// Teile, die bleiben, solange es das Netz gibt
    pub fixed: Vec<u32>,
    /// Ein einziges Strahlennetz über den eigenen Ecken, siehe [`GpuMesh::bare`]
    pub blas: Option<Accel>,
}

/// Nummern der Materialien und ihre Schalter: Stand für einen Hintergrund-Thread
#[derive(Clone, Default)]
pub struct Names {
    ids: HashMap<String, u32>,
    edition: u32,
    flags: Vec<u32>,
    flesh: Vec<bool>,
    kinds: Vec<u32>,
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
            key: 0,
            gpu,
            buf: None,
            skin: 0,
            morph_of: 0,
            morphs: 0,
            vertex_count: 0,
            rt_all: 0,
            rt_need: [0; 2],
            depth: 0,
            center: info.center,
            radius: info.radius,
            min: info.min,
            max: info.max,
            material_names: vec![],
            tris: 0,
            cut: false,
            glow: None,
            blows: false,
            clear: Default::default(),
            flesh: false,
            turf: Default::default(),
            balls: vec![],
            linked: true,
            edition: 0,
            reach: Default::default(),
            model: None,
            rays: vec![],
            fixed: vec![],
            blas: None,
            info,
        }
    }
    /// Fertig für die Karte, samt Materialtabelle und grobem Strahlennetz. Läuft neben dem Spiel.
    pub fn ready(l: &mut Loader, name: &str, m: Model, names: &Names) -> Result<Self> {
        let ids: Vec<u32> = m.info.materials.iter().map(|n| names.id(name, n)).collect::<Result<_>>()?;
        let glow = Glow::new(&m, |n| names.shine.get(*names.ids.get(n)? as usize).copied())?;
        let clear = Clear::of(ids.iter().map(|i| names.kinds[*i as usize]));
        let mut g = Self::make(l, name, m, &ids, clear)?;
        let flags: Vec<u32> = ids.iter().map(|i| names.flags[*i as usize]).collect();
        g.glow = glow;
        (g.cut, g.blows) = (flags.iter().any(|f| f & CUTOUT != 0), blows(&flags));
        g.flesh = ids.iter().any(|i| names.flesh[*i as usize]);
        (g.linked, g.edition) = (true, names.edition);
        Ok(g)
    }
    /// Wegwerfen, sobald kein Bild es mehr braucht
    pub(crate) fn scrap(self, gpu: &skald_gpu::Gpu) {
        self.buf.into_iter().for_each(|b| gpu.destroy_buffer(b));
        self.blas.into_iter().for_each(|b| gpu.destroy_accel(b));
    }
    fn make(l: &mut Loader, name: &str, m: Model, ids: &[u32], clear: Clear) -> Result<Self> {
        let p = Packed::new(&m, ids);
        let buf = l.buffer(name, &p.data)?;
        let mut g = p.mesh(name, m, buf);
        g.clear = clear;
        if let Some(m) = &g.model {
            g.fixed = fixed(m);
            for (k, r) in g.fixed.iter().zip(RayGpu::build(l, m, &g.fixed, clear.kinds != 0)?) {
                g.rays[*k as usize].ray = Some(r);
            }
        }
        Ok(g)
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
    /// Netz laden oder ersetzen. Die Materialtabelle entsteht in [`Self::commit`].
    pub fn mesh(&mut self, name: &str, m: Model) -> Result<u32> {
        let ids = vec![0; m.info.materials.len()];
        if self.loader.is_none() {
            self.loader = Some(Loader::new(&self.gpu)?);
        }
        let shine =
            |n: &str| self.materials.get(*self.material_ids.get(n)? as usize).map(|m| (m.emissive, m.glow_mask));
        let glow = Glow::new(&m, shine)?;
        let clear = self.clear(m.info.materials.iter());
        let mut g = GpuMesh::make(self.loader.as_mut().unwrap(), name, m, &ids, clear)?;
        g.glow = glow;
        self.dirty = true;
        Ok(self.put_mesh(name, g))
    }
    /// Für [`GpuMesh::ready`]
    pub fn names(&self) -> Names {
        Names {
            ids: self.material_ids.clone(),
            edition: self.edition,
            flags: self.materials.iter().map(|m| m.flags).collect(),
            flesh: self.materials.iter().map(|m| m.flags & FLESH != 0).collect(),
            kinds: self.materials.iter().map(|m| m.glass.kind).collect(),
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
                self.stream.remove(&self.gpu, &mut self.meshes[id as usize]);
                let old = std::mem::replace(&mut self.meshes[id as usize], new);
                old.buf.into_iter().for_each(|b| self.gpu.destroy_buffer(b));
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
        self.stream.add(id, &mut self.meshes[id as usize]);
        self.mesh_ids.insert(name.into(), id);
        self.rows.push(id);
        self.moves += 1;
        id
    }

    /// Netz von der Karte nehmen. Seine Nummer bleibt frei für ein späteres.
    pub fn drop_mesh(&mut self, name: &str) {
        let Some(id) = self.mesh_ids.remove(name) else { return };
        let m = &mut self.meshes[id as usize];
        self.stream.remove(&self.gpu, m);
        if let Some(b) = m.buf.take() {
            self.gpu.destroy_buffer(b);
        }
        (m.gpu, m.skin, m.rt_all, m.depth) = (MeshGpu::zeroed(), 0, 0, 0);
        m.material_names.clear();
        self.drop_skinned_of(id);
        self.moves += 1;
        self.holes.push(id);
        self.rows.push(id);
    }
}
