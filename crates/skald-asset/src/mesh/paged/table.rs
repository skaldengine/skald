//! Aufbau von `.skm`: Kennung, Länge des Kopfs, Kopf als JSON, dann benannte Blöcke, dann Seiten und Strahlenteile.
//! Jedes Stück ist für sich verdichtet und lässt sich allein lesen.
use super::{Blob, Figure, Grid, Model, PAGE};
use crate::mesh::{
    MESH_VERSION, MeshInfo, Reach,
    rays::{RayLevel, RayPart},
};
use anyhow::{Context, Result, ensure};
use bytemuck::{Pod, Zeroable};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, io::Write, path::Path};

const MAGIC: &[u8; 4] = b"SKMP";

/// Seite in der Datei
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default, Debug, PartialEq)]
pub struct PageInfo {
    /// Beginn hinter dem Kopf
    pub at: u64,
    pub len: u32,
    /// Bytes auf der Karte
    pub size: u32,
    /// Erste Voraussetzung und wie viele
    pub need: u32,
    pub needs: u32,
}
/// Strahlenteil in der Datei
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default, Debug, PartialEq)]
pub struct PartInfo {
    pub at: u64,
    pub len: u32,
    pub verts: u32,
    pub tris: u32,
    pub holes: u32,
    pub uv: [f32; 4],
    pub min: [f32; 3],
    pub max: [f32; 3],
}
impl PartInfo {
    pub fn new(p: &RayPart) -> Self {
        Self {
            verts: p.corners.len() as u32,
            tris: p.tris.len() as u32,
            holes: p.holes as u32,
            uv: p.uv,
            min: p.min.into(),
            max: p.max.into(),
            ..Default::default()
        }
    }
}
/// Benannter Block: Beginn hinter dem Kopf, Länge in der Datei, Länge ausgepackt
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Block {
    at: u64,
    len: usize,
    raw: usize,
}

#[derive(Serialize, Deserialize)]
pub(super) struct Head {
    pub info: MeshInfo,
    grid: Grid,
    depth: u32,
    levels: Vec<RayLevel>,
    blocks: BTreeMap<String, Block>,
}
impl Head {
    /// Kopf und wo die Daten beginnen
    pub fn read(path: &Path) -> Result<(Self, u64)> {
        let old = || format!("{}: outdated format, delete the file to cook it again", path.display());
        let n = skald_files::read_range(path, 0, 8)?;
        ensure!(&n[..4] == MAGIC, old());
        let len = u32::from_le_bytes(n[4..].try_into()?) as usize;
        let head = zstd::decode_all(&skald_files::read_range(path, 8, len)?[..])?;
        let v: Version = serde_json::from_slice(&head)?;
        ensure!(v.info.version == MESH_VERSION, old());
        Ok((serde_json::from_slice(&head).with_context(old)?, 8 + len as u64))
    }
}
/// Zuerst nur die Nummer: Der Rest kann in einer anderen Fassung anders heißen
#[derive(Deserialize)]
struct Version {
    info: OnlyVersion,
}
#[derive(Deserialize)]
struct OnlyVersion {
    version: u32,
}

/// Namen der Blöcke, die jedes Netz haben kann. Alle übrigen landen in [`Model::extra`]
const OWN: [&str; 15] = [
    "nodes", "root", "pages", "needs", "parts", "reach", "verts", "skin", "clusters", "cverts", "ctris", "rt_idx",
    "rt_mat", "morph_of", "morphs",
];

/// Schreibt Blöcke hintereinander und merkt sich, wo
#[derive(Default)]
struct Sheet {
    data: Vec<u8>,
    blocks: BTreeMap<String, Block>,
}
impl Sheet {
    fn add(&mut self, name: &str, b: &[u8]) -> Result<()> {
        if !b.is_empty() {
            let z = zstd::bulk::compress(b, 6)?;
            self.blocks.insert(name.into(), Block { at: self.data.len() as u64, len: z.len(), raw: b.len() });
            self.data.extend(z);
        }
        Ok(())
    }
    fn list<T: Pod>(&mut self, name: &str, v: &[T]) -> Result<()> {
        self.add(name, bytemuck::cast_slice(v))
    }
}

impl Model {
    /// `bodies`: erst die Seiten, dann die Strahlenteile
    pub(super) fn write(mut self, path: &Path, bodies: &[Vec<u8>]) -> Result<Self> {
        let mut s = Sheet::default();
        s.list("nodes", &self.nodes)?;
        if !self.root.clusters.is_empty() {
            s.add("root", &self.root.encode()?)?;
        }
        s.list("needs", &self.needs)?;
        s.add("reach", &self.reach.bytes())?;
        let f = &self.figure;
        s.list("verts", &f.vertices)?;
        s.list("skin", &f.skin)?;
        s.list("clusters", &f.clusters)?;
        s.list("cverts", &f.cluster_verts)?;
        s.list("ctris", &f.cluster_tris)?;
        s.list("rt_idx", &f.rt_indices)?;
        s.list("rt_mat", &f.rt_materials)?;
        s.list("morph_of", &f.morph_of)?;
        s.list("morphs", &f.morphs)?;
        for (n, b) in &self.extra {
            ensure!(!OWN.contains(&n.as_str()), "the block name '{n}' is taken");
            s.add(n, b)?;
        }
        // Die Tabellen der Seiten stehen hinter ihnen, denn sie nennen ihre Orte
        let slots = self.pages.iter_mut().map(|p| (&mut p.at, &mut p.len));
        for ((at, len), b) in slots.chain(self.parts.iter_mut().map(|p| (&mut p.at, &mut p.len))).zip(bodies) {
            (*at, *len) = (s.data.len() as u64, b.len() as u32);
            s.data.extend_from_slice(b);
        }
        s.list("pages", &self.pages)?;
        s.list("parts", &self.parts)?;
        let head = Head {
            info: self.info.clone(),
            grid: self.grid,
            depth: self.depth,
            levels: self.levels.clone(),
            blocks: s.blocks,
        };
        let head = zstd::bulk::compress(&serde_json::to_vec(&head)?, 6)?;
        // Erst daneben schreiben, dann umbenennen: So sieht niemand eine halbe Datei
        let tmp = path.with_extension("tmp");
        let mut f = std::io::BufWriter::new(std::fs::File::create(&tmp)?);
        f.write_all(MAGIC)?;
        f.write_all(&(head.len() as u32).to_le_bytes())?;
        f.write_all(&head)?;
        f.write_all(&s.data)?;
        f.into_inner().map_err(|e| e.into_error())?;
        std::fs::rename(tmp, path)?;
        (self.path, self.start) = (path.into(), 8 + head.len() as u64);
        Ok(self)
    }

    pub(super) fn read(path: &Path) -> Result<Self> {
        let (h, start) = Head::read(path)?;
        let raw = |n: &str| -> Result<Vec<u8>> {
            let Some(b) = h.blocks.get(n) else { return Ok(vec![]) };
            let z = skald_files::read_range(path, start + b.at, b.len)?;
            let v = zstd::bulk::decompress(&z, b.raw)?;
            ensure!(v.len() == b.raw, "the block '{n}' is damaged");
            Ok(v)
        };
        fn list<T: Pod>(b: Vec<u8>) -> Vec<T> {
            bytemuck::pod_collect_to_vec(&b)
        }
        let extra = h.blocks.keys().filter(|n| !OWN.contains(&n.as_str()));
        let extra = extra.map(|n| Ok((n.clone(), raw(n)?))).collect::<Result<_>>()?;
        let mut root = Blob::default();
        if h.blocks.contains_key("root") {
            root = Blob::decode(&raw("root")?, usize::MAX)?;
            root.link();
        }
        let m = Self {
            grid: h.grid,
            nodes: list(raw("nodes")?),
            depth: h.depth,
            root,
            pages: list(raw("pages")?),
            needs: list(raw("needs")?),
            levels: h.levels.clone(),
            parts: list(raw("parts")?),
            reach: Reach::read(&raw("reach")?, h.info.materials.len()),
            figure: Figure {
                vertices: list(raw("verts")?),
                skin: list(raw("skin")?),
                clusters: list(raw("clusters")?),
                cluster_verts: list(raw("cverts")?),
                cluster_tris: list(raw("ctris")?),
                rt_indices: list(raw("rt_idx")?),
                rt_materials: list(raw("rt_mat")?),
                morph_of: list(raw("morph_of")?),
                morphs: list(raw("morphs")?),
            },
            extra,
            path: path.into(),
            start,
            info: h.info.clone(),
        };
        ensure!(m.pages.iter().all(|p| p.size as usize <= PAGE), "a page is too large");
        Ok(m)
    }
}
