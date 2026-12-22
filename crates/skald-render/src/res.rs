//! Alles, was auf der Grafikkarte liegt: Netze, Texturen, Materialien.
use crate::gpu_types::*;
use anyhow::{Context, Result};
use bytemuck::Zeroable;
use serde::{Deserialize, Serialize};
use skald_asset::{Format, Mesh, Texture};
use skald_gpu::{Accel, BlasGeo, Buffer, Gpu, Image, ImageDesc, vk};
use std::{collections::HashMap, sync::Arc};

/// Eine Materiallage, z. B. „gold“ aus `assets/materials.toml`.
#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct LayerDesc {
    /// Name des Textursatzes
    pub set: String,
    /// Kantenlänge einer Kachel in Metern
    pub size: f32,
    pub tint: [f32; 3],
    pub rough: f32,
    pub metal: f32,
    pub bump: f32,
    /// Sichtbare Tiefe in Metern (nur bei UV und Boden)
    pub depth: f32,
    pub uv: bool,
    /// Feine Struktur aus der Nähe und Flecken aus der Ferne (nur ohne UV), 0 = aus
    pub detail: f32,
}
impl Default for LayerDesc {
    fn default() -> Self {
        Self {
            set: "rock".into(),
            size: 1.0,
            tint: [1.0; 3],
            rough: 1.0,
            metal: 1.0,
            bump: 1.0,
            depth: 0.0,
            uv: false,
            detail: 1.0,
        }
    }
}
#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct MaterialDesc {
    pub a: LayerDesc,
    /// Zweite Lage. Die Alpha-Maske der Ecken steuert, wo sie erscheint.
    pub b: Option<LayerDesc>,
    /// Nur Gelände: Fels, der von selbst an steilen Stellen erscheint
    pub c: Option<LayerDesc>,
    /// Härte des Übergangs zwischen den Lagen
    pub blend: f32,
    pub emissive: [f32; 3],
    /// 1 = Leuchten nur dort, wo die Textur-Maske es erlaubt, -1 = nach dem Zufallswert der Ecken
    pub glow_mask: f32,
    pub sss: f32,
    pub sparkle: f32,
    /// Wie gern Schnee liegen bleibt
    pub snow: f32,
    pub two_sided: bool,
    /// Blätter: `name_alpha.png` schneidet die Form aus, Licht scheint durch
    pub cutout: bool,
    pub cloth: bool,
    /// Holz: Maserung läuft an jedem Balken entlang (Richtung trägt art/maserung.py ein)
    pub grain: bool,
    /// Schmutz, Wasserläufe und abgeriebene Kanten 0..1, ohne Angabe 0.6 auf allem, was nicht leuchtet
    pub wear: Option<f32>,
    /// Moos in Fugen und auf Absätzen, dazu Flechten, 0..1. Beim Gelände wächst es auf dem Fels
    pub moss: f32,
    /// Knitterfalten, ohne Angabe 1 auf Stoff
    pub folds: Option<f32>,
    /// Sonderform: "terrain", "runes", "gem", "ember", "mountain" oder leer
    pub special: String,
}
impl Default for MaterialDesc {
    fn default() -> Self {
        Self {
            a: Default::default(),
            b: None,
            c: None,
            blend: 3.0,
            emissive: [0.0; 3],
            glow_mask: 0.0,
            sss: 0.0,
            sparkle: 0.0,
            snow: 1.0,
            two_sided: false,
            cutout: false,
            cloth: false,
            grain: false,
            wear: None,
            moss: 0.0,
            folds: None,
            special: String::new(),
        }
    }
}

/// Ein geladener Textursatz: [Farbe+Höhe, Normale, ORM+Maske] plus Mittelwerte.
#[derive(Clone, Copy, Debug)]
pub struct TexSet {
    pub ids: [u32; 3],
    pub mean: [f32; 3],
    pub mean_rough: f32,
    pub mean_metal: f32,
}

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
    pub center: glam::Vec3,
    pub radius: f32,
    pub min: glam::Vec3,
    pub max: glam::Vec3,
    pub material_names: Vec<String>,
    pub tris: usize,
    /// Hat ausgeschnittene Blätter
    pub cut: bool,
}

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

pub struct Resources {
    pub gpu: Arc<Gpu>,
    pub meshes: Vec<GpuMesh>,
    pub mesh_ids: HashMap<String, u32>,
    pub sets: HashMap<String, TexSet>,
    pub images: Vec<Image>,
    pub materials: Vec<MaterialGpu>,
    pub material_ids: HashMap<String, u32>,
    pub skinned: Vec<Skinned>,
    pub pool: Option<Buffer>,
    pub mesh_buf: Option<Buffer>,
    pub material_buf: Option<Buffer>,
    dirty: bool,
    /// Nicht alle Textursätze sind da, weil das Spiel szenenweise lädt
    pub partial: bool,
    /// Plätze entladener Netze, die das nächste bekommt
    holes: Vec<u32>,
}

fn vk_format(f: Format) -> vk::Format {
    match f {
        Format::Bc7Srgb => vk::Format::BC7_SRGB_BLOCK,
        Format::Bc7 => vk::Format::BC7_UNORM_BLOCK,
        Format::Bc5 => vk::Format::BC5_UNORM_BLOCK,
        Format::Bc4 => vk::Format::BC4_UNORM_BLOCK,
        Format::Rgba16f => vk::Format::R16G16B16A16_SFLOAT,
        Format::R8 => vk::Format::R8_UNORM,
        Format::Rg8 => vk::Format::R8G8_UNORM,
        Format::Bc6h => vk::Format::BC6H_UFLOAT_BLOCK,
    }
}

impl Resources {
    pub fn new(gpu: &Arc<Gpu>) -> Self {
        Self {
            gpu: gpu.clone(),
            meshes: vec![],
            mesh_ids: HashMap::new(),
            sets: HashMap::new(),
            images: vec![],
            materials: vec![],
            material_ids: HashMap::new(),
            skinned: vec![],
            pool: None,
            mesh_buf: None,
            material_buf: None,
            dirty: true,
            partial: false,
            holes: vec![],
        }
    }
    pub fn texture(&mut self, name: &str, t: &Texture) -> Result<u32> {
        let mut d =
            ImageDesc::d3(name, vk_format(t.format), t.size[0], t.size[1], t.size[2]).mips(t.offsets.len() as u32);
        d.usage &= !vk::ImageUsageFlags::TRANSFER_SRC;
        let img = self.gpu.image(&d)?;
        self.gpu.fill_image(&img, &t.data, &t.offsets)?;
        let id = img.tex;
        self.images.push(img);
        Ok(id)
    }
    /// Bilder mit aufeinanderfolgenden Nummern, Rückgabe: die erste.
    pub fn sequence(&mut self, name: &str, t: impl ExactSizeIterator<Item = Texture>) -> Result<u32> {
        let first = self.gpu.reserve_images(t.len() as u32);
        for (i, t) in t.enumerate() {
            self.texture(name, &t)?;
            self.gpu.fixed_image(self.images.last().unwrap(), first + i as u32);
        }
        Ok(first)
    }
    /// Textursatz laden oder im Dev-Modus ersetzen.
    pub fn set(&mut self, name: &str, t: &[Texture; 3]) -> Result<()> {
        let mut ids = [0; 3];
        for (i, k) in t.iter().enumerate() {
            ids[i] = self.texture(&format!("{name}[{i}]"), k)?;
        }
        if let Some(old) = self.sets.insert(
            name.into(),
            TexSet {
                ids,
                mean: [t[0].mean[0], t[0].mean[1], t[0].mean[2]],
                mean_rough: t[2].mean[1],
                mean_metal: t[2].mean[2],
            },
        ) {
            for id in old.ids {
                if let Some(i) = self.images.iter().position(|i| i.tex == id) {
                    let img = self.images.swap_remove(i);
                    self.gpu.destroy_image(img);
                }
            }
        }
        Ok(())
    }

    /// Textursatz von der Karte nehmen. Materialien, die ihn nennen, zeigen bis zum nächsten Laden einen anderen.
    pub fn drop_set(&mut self, name: &str) {
        for id in self.sets.remove(name).into_iter().flat_map(|s| s.ids) {
            if let Some(i) = self.images.iter().position(|i| i.tex == id) {
                let img = self.images.swap_remove(i);
                self.gpu.destroy_image(img);
            }
        }
        self.dirty = true;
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

    /// Netz laden oder ersetzen. Raytracing-Daten entstehen gesammelt in [`Self::commit`].
    pub fn mesh(&mut self, name: &str, m: &Mesh) -> Result<u32> {
        let mut chunks = vec![];
        for (k, c) in m.clusters.chunks(64).enumerate() {
            let mut center = glam::Vec3::ZERO;
            for x in c {
                center += glam::Vec3::from_slice(&x.sphere[..3]) / c.len() as f32;
            }
            // Fehlerkugeln gehören dazu, sonst wäre die Vorauswahl nicht sicher
            let r = c
                .iter()
                .flat_map(|x| [x.sphere, x.lod_sphere, x.parent_sphere])
                .map(|s| center.distance(glam::Vec3::from_slice(&s[..3])) + s[3])
                .fold(0.0, f32::max);
            chunks.push(ChunkGpu {
                sphere: [center.x, center.y, center.z, r],
                min_error: c.iter().map(|x| x.lod_error).fold(f32::MAX, f32::min),
                max_parent: c.iter().map(|x| x.parent_error).fold(0.0, f32::max),
                first: k as u32 * 64,
                count: c.len() as u32,
            });
        }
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
        let gm = GpuMesh {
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
        };
        self.dirty = true;
        if let Some(&id) = self.mesh_ids.get(name) {
            let old = std::mem::replace(&mut self.meshes[id as usize], gm);
            old.buf.into_iter().for_each(|b| self.gpu.destroy_buffer(b));
            if let Some(b) = old.blas {
                self.gpu.destroy_accel(b);
            }
            return Ok(id);
        }
        let id = match self.holes.pop() {
            Some(i) => {
                self.meshes[i as usize] = gm;
                i
            }
            None => {
                self.meshes.push(gm);
                self.meshes.len() as u32 - 1
            }
        };
        self.mesh_ids.insert(name.into(), id);
        Ok(id)
    }

    /// Materialtabelle aus den Textbeschreibungen bauen.
    pub fn set_materials(&mut self, descs: &[(String, MaterialDesc)]) -> Result<()> {
        let mut out = vec![];
        let mut ids = HashMap::new();
        for (name, d) in descs {
            let layer = |l: &LayerDesc| -> Result<(LayerGpu, TexSet)> {
                // Lädt das Spiel szenenweise, fehlen Sätze anderer Szenen: ihr Material ist dann nirgends zu sehen
                let s = *self
                    .sets
                    .get(&l.set)
                    .or_else(|| self.sets.values().next().filter(|_| self.partial))
                    .with_context(|| {
                        format!("Material '{name}': texture set '{}' is missing. Available: {:?}", l.set, {
                            let mut k: Vec<_> = self.sets.keys().collect();
                            k.sort();
                            k
                        })
                    })?;
                Ok((
                    LayerGpu {
                        base: s.ids[0],
                        norm: s.ids[1],
                        orm: s.ids[2],
                        tile: 1.0 / l.size,
                        tint: [l.tint[0], l.tint[1], l.tint[2], l.detail],
                        rough: l.rough,
                        metal: l.metal,
                        bump: l.bump,
                        pom: l.depth,
                    },
                    s,
                ))
            };
            let (a, s) = layer(&d.a)?;
            let (b, sb) = match &d.b {
                Some(b) => layer(b)?,
                None => (a, s),
            };
            let c = match &d.c {
                Some(c) => layer(c)?.0,
                None => LayerGpu { tile: 0.0, ..a },
            };
            let mut flags = 0;
            for (on, f) in [
                (d.a.uv, 1),
                (d.b.as_ref().is_some_and(|b| b.uv), 2),
                (d.b.is_some() && d.special != "runes", 4),
                (d.two_sided || d.cutout, 8),
                (d.cutout, 4096),
                (d.snow <= 0.0, 128),
                (d.cloth, 256),
                (d.grain, 1024),
            ] {
                flags |= if on { f } else { 0 };
            }
            flags |= match d.special.as_str() {
                "" => 0,
                "terrain" => 16,
                "runes" => 32,
                "gem" => 64,
                "ember" => 512,
                "mountain" => 2048,
                x => anyhow::bail!(
                    "Material '{name}': unknown special '{x}'. Allowed: terrain, runes, gem, ember, mountain"
                ),
            };
            let _ = sb;
            ids.insert(name.clone(), out.len() as u32);
            out.push(MaterialGpu {
                a,
                b,
                c,
                emissive: d.emissive,
                flags,
                mean: [0, 1, 2].map(|i| s.mean[i] * d.a.tint[i]),
                mean_rough: s.mean_rough * d.a.rough,
                mean_metal: s.mean_metal * d.a.metal,
                sss: d.sss,
                folds: d.folds.unwrap_or(d.cloth as u8 as f32),
                sparkle: d.sparkle,
                blend_sharp: d.blend,
                snow_scale: d.snow,
                glow_mask: d.glow_mask,
                wear: if d.special.is_empty() && !d.cloth && !d.cutout {
                    d.wear.unwrap_or(if d.emissive == [0.0; 3] && !d.a.uv && d.sss == 0.0 { 0.6 } else { 0.0 })
                } else {
                    0.0
                },
                moss: d.moss,
            });
        }
        self.materials = out;
        self.material_ids = ids;
        self.dirty = true;
        Ok(())
    }

    /// Verformbare Instanz eines Netzes anlegen.
    pub fn add_skinned(&mut self, mesh: u32, bones: usize) -> Result<u32> {
        anyhow::ensure!(
            self.meshes[mesh as usize].skin != 0,
            "mesh '{}' has no skeleton",
            self.meshes[mesh as usize].name
        );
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

    /// Nach dem Laden: Raytracing-Netze bauen und Tabellen hochladen.
    pub fn commit(&mut self) -> Result<()> {
        if !self.dirty {
            return Ok(());
        }
        self.dirty = false;
        let todo: Vec<usize> = (0..self.meshes.len())
            .filter(|i| self.meshes[*i].blas.is_none() && self.meshes[*i].rt_tris > 0 && self.meshes[*i].skin == 0)
            .collect();
        let geos: Vec<_> = todo
            .iter()
            .map(|i| {
                let m = &self.meshes[*i];
                BlasGeo {
                    vertices: m.gpu.verts,
                    stride: size_of::<skald_asset::Vertex>() as u64,
                    vertex_count: m.vertex_count,
                    indices: m.gpu.rt_idx,
                    tris: m.rt_tris,
                    opaque: !m.material_names.iter().any(|n| {
                        self.material_ids.get(n).is_some_and(|i| self.materials[*i as usize].flags & 4096 != 0)
                    }),
                }
            })
            .collect();
        for (i, b) in todo.iter().zip(self.gpu.build_blas(&geos)?) {
            self.meshes[*i].blas = Some(b);
        }
        for m in self.meshes.iter_mut().filter(|m| m.buf.is_some()) {
            let buf = m.buf.as_ref().unwrap();
            m.cut = m
                .material_names
                .iter()
                .any(|n| self.material_ids.get(n).is_some_and(|i| self.materials[*i as usize].flags & 4096 != 0));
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
        }
        let table: Vec<MeshGpu> = self.meshes.iter().map(|m| m.gpu).collect();
        let mb = self.gpu.buffer_with("meshes", &table)?;
        let tb = self.gpu.buffer_with("materials", &self.materials)?;
        for o in [self.mesh_buf.replace(mb), self.material_buf.replace(tb)].into_iter().flatten() {
            self.gpu.destroy_buffer(o);
        }
        Ok(())
    }
}
