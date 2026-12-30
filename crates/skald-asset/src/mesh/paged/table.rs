use super::{Blob, Figure, Grid, Model, PAGE};
use crate::{
    mesh::{
        MESH_VERSION, MeshInfo, Reach,
        rays::{RayLevel, RayPart},
    },
    packed,
};
use anyhow::{Context, Result, ensure};
use bytemuck::{Pod, Zeroable};
use serde::{Deserialize, Serialize};
use skald_files::{Grip, hash};
use std::{collections::BTreeMap, io::Write, path::Path};

const MAGIC: &[u8; 4] = b"SKMP";
pub(super) const HEAD: usize = 4 << 10;
pub(super) const START: usize = 24;
const SMALL: usize = 64 << 10;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default, Debug, PartialEq)]
pub struct PageInfo {
    pub at: u64,
    pub len: u32,
    pub size: u32,
    pub need: u32,
    pub needs: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default, Debug, PartialEq)]
pub struct PartInfo {
    pub at: u64,
    pub len: u32,
    pub verts: u32,
    pub tris: u32,
    pub card: f32,
    pub uv: [f32; 4],
    pub min: [f32; 3],
    pub max: [f32; 3],
}
impl PartInfo {
    pub fn new(p: &RayPart) -> Self {
        Self {
            verts: p.corners.len() as u32,
            tris: p.tris.len() as u32,
            card: p.card,
            uv: p.uv,
            min: p.min.into(),
            max: p.max.into(),
            ..Default::default()
        }
    }
}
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
    pub fn read(path: &Path, file: &Grip) -> Result<(Self, [u8; START], u64)> {
        let old = || format!("{}: outdated format, delete the file to cook it again", path.display());
        let first: [u8; START] = file.range(0, START)?[..].try_into()?;
        ensure!(&first[..4] == MAGIC, old());
        let len = u32::from_le_bytes(first[4..8].try_into()?) as usize;
        let head = zstd::decode_all(&file.range(START as u64, len)?[..]).with_context(old)?;
        let head: Self = serde_json::from_slice(&head).with_context(old)?;
        ensure!(head.info.version == MESH_VERSION, old());
        Ok((head, first, START as u64 + len as u64))
    }
}

const OWN: [&str; 15] = [
    "nodes", "root", "pages", "needs", "parts", "reach", "verts", "skin", "clusters", "cverts", "ctris", "rt_idx",
    "rt_mat", "morph_of", "morphs",
];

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
        let sum = hash([hash(&head), hash(&s.data)].concat().as_bytes());
        let first = [&MAGIC[..], &(head.len() as u32).to_le_bytes()[..], &sum.as_bytes()[..START - 8]].concat();
        let tmp = skald_files::beside(path);
        let mut f = std::io::BufWriter::new(std::fs::File::create(&tmp)?);
        f.write_all(&first)?;
        f.write_all(&head)?;
        f.write_all(&s.data)?;
        f.into_inner().map_err(|e| e.into_error())?;
        std::fs::rename(tmp, path)?;
        (self.path, self.start) = (path.into(), (START + head.len()) as u64);
        self.first = first[..].try_into()?;
        Ok(self)
    }

    pub(super) fn read(path: &Path) -> Result<Self> {
        let file = Grip::new(path, SMALL)?;
        let (h, first, start) = Head::read(path, &file)?;
        let raw = |n: &str| -> Result<Vec<u8>> {
            let Some(b) = h.blocks.get(n) else { return Ok(vec![]) };
            let z = file.range(start.saturating_add(b.at), b.len)?;
            let v = packed::unpack(&z, b.raw)?;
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
            first,
            start,
            info: h.info.clone(),
        };
        ensure!(m.pages.iter().all(|p| p.size as usize <= PAGE), "a page is too large");
        Ok(m)
    }
}
