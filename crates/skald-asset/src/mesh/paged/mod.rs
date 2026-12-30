mod blob;
mod build;
mod groups;
mod quant;
mod seams;
mod surface;
mod table;
mod tree;
mod unseen;

pub use blob::{Blob, FINEST, GROW_BLADES, GROW_CARDS, GROW_NOT, HERE, PageCluster, cluster_size};
pub use quant::{Corner, Grid, uv_range};
pub use surface::Face;
pub use table::{Block, PageInfo, PartInfo};
pub use tree::{FAN, LEAF, Node, hull, tree};

use super::{
    Mesh, MeshInfo, MorphEntry, Reach, Skin, Vertex,
    rays::{RayLevel, RayPart, rays},
};
use anyhow::{Context, Result};
use rayon::prelude::*;
use skald_files::Grip;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
use table::{HEAD, Head};

pub const PAGE: usize = 128 << 10;

#[derive(Default, Clone, Debug)]
pub struct Model {
    pub info: MeshInfo,
    pub grid: Grid,
    pub nodes: Vec<Node>,
    pub depth: u32,
    pub root: Blob,
    pub pages: Vec<PageInfo>,
    pub needs: Vec<u32>,
    pub levels: Vec<RayLevel>,
    pub parts: Vec<PartInfo>,
    pub reach: Reach,
    pub figure: Figure,
    pub extra: BTreeMap<String, Vec<u8>>,
    path: PathBuf,
    start: u64,
}
#[derive(Default, Clone, Debug)]
pub struct Figure {
    pub vertices: Vec<Vertex>,
    pub skin: Vec<Skin>,
    pub clusters: Vec<PageCluster>,
    pub cluster_verts: Vec<u32>,
    pub cluster_tris: Vec<u32>,
    pub rt_indices: Vec<u32>,
    pub rt_materials: Vec<u32>,
    pub morph_of: Vec<u32>,
    pub morphs: Vec<MorphEntry>,
}

impl Figure {
    fn new(m: &Mesh, clusters: Vec<PageCluster>) -> Self {
        Self {
            vertices: m.vertices.clone(),
            skin: m.skin.clone(),
            clusters,
            cluster_verts: m.cluster_verts.clone(),
            cluster_tris: m.cluster_tris.clone(),
            rt_indices: m.rt_indices.clone(),
            rt_materials: m.rt_materials.clone(),
            morph_of: m.morph_of.clone(),
            morphs: m.morphs.clone(),
        }
    }
}

impl Mesh {
    pub fn save(&self, path: &Path) -> Result<Model> {
        let mut m = Model { info: self.info.clone(), reach: Reach::new(self), ..Default::default() };
        m.extra.clone_from(&self.extra);
        let mut bodies = vec![];
        if !self.skin.is_empty() {
            let (nodes, depth, clusters) = build::whole(self);
            (m.nodes, m.depth, m.grid) = (nodes, depth, Grid::new(self.info.min, self.info.max));
            m.figure = Figure::new(self, clusters);
            return m.write(path, &bodies);
        }
        let b = build::build(self);
        (m.grid, m.nodes, m.depth, m.root) = (b.grid, b.nodes, b.depth, b.root);
        bodies = b.pages.par_iter().map(Blob::encode).collect::<Result<_>>()?;
        for (p, n) in b.pages.iter().zip(&b.needs) {
            let size = p.size() as u32;
            m.pages.push(PageInfo { size, need: m.needs.len() as u32, needs: n.len() as u32, ..Default::default() });
            m.needs.extend(n);
        }
        let r = rays(self, &m.grid);
        m.levels = r.levels;
        m.info.rt_error = m.levels.first().map_or(0.0, |l| l.error);
        m.parts = r.parts.iter().map(PartInfo::new).collect();
        bodies.extend(r.parts.par_iter().map(RayPart::encode).collect::<Result<Vec<_>>>()?);
        m.write(path, &bodies)
    }
}

impl Model {
    pub fn info(path: &Path) -> Result<MeshInfo> {
        Ok(Head::read(path, &Grip::new(path, HEAD)?)?.0.info)
    }
    pub fn open(path: &Path) -> Result<Self> {
        Self::read(path).with_context(|| format!("{} cannot be used", path.display()))
    }
    pub fn slim(mut self) -> Self {
        (self.nodes, self.root, self.reach) = Default::default();
        (self.figure, self.extra) = Default::default();
        self
    }
    pub fn page(&self, n: usize) -> Result<Blob> {
        let p = &self.pages[n];
        let b = skald_files::read_range(&self.path, self.start + p.at, p.len as usize)?;
        let mut b = Blob::decode(&b, PAGE)?;
        b.link();
        Ok(b)
    }
    pub fn part(&self, n: usize) -> Result<RayPart> {
        let p = &self.parts[n];
        let b = skald_files::read_range(&self.path, self.start + p.at, p.len as usize)?;
        RayPart::decode(&b, p.uv, p.min.into(), p.max.into(), p.holes != 0)
    }
}
