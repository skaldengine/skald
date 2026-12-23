//! Netze in Seiten: Die Karte hält von einem Netz nur, was zu sehen ist. Grobe Cluster liegen immer dort, feine kommen
//! und gehen in Seiten zu höchstens [`PAGE`] Bytes.
mod blob;
mod build;
mod groups;
mod quant;
mod seams;
mod table;
mod tree;

pub use blob::{Blob, FINEST, HERE, PageCluster, cluster_size};
pub use quant::{Corner, Grid, uv_range};
pub use table::{Block, PageInfo, PartInfo};
pub use tree::{LEAF, Node};

use super::{
    Mesh, MeshInfo, MorphEntry, Reach, Skin, Vertex,
    rays::{RayLevel, RayPart, rays},
};
use anyhow::{Context, Result};
use glam::Vec3;
use rayon::prelude::*;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
use table::Head;

/// Platz einer Seite auf der Karte
pub const PAGE: usize = 128 << 10;

/// Ein Netz, wie es in der Datei steht. Seiten und Strahlenteile werden einzeln nachgelesen.
#[derive(Default, Clone, Debug)]
pub struct Model {
    pub info: MeshInfo,
    pub grid: Grid,
    pub nodes: Vec<Node>,
    /// Schritte von der Wurzel des Baums bis zu den Gruppen
    pub depth: u32,
    /// Was immer auf der Karte liegt
    pub root: Blob,
    pub pages: Vec<PageInfo>,
    /// Voraussetzungen aller Seiten hintereinander, siehe [`PageInfo::needs`]
    pub needs: Vec<u32>,
    /// Stufen für Raytracing, von fein nach grob
    pub levels: Vec<RayLevel>,
    pub parts: Vec<PartInfo>,
    pub reach: Reach,
    /// Nur Figuren, sonst leer: gemeinsame Ecken, die sich verformen
    pub figure: Figure,
    /// Weitere Daten mit eigenem Namen, etwa für Gesichter. Unbekannte stören niemanden
    pub extra: BTreeMap<String, Vec<u8>>,
    path: PathBuf,
    /// Hier beginnen in der Datei die Daten hinter dem Kopf
    start: u64,
}
/// Netz einer Figur: Listen über gemeinsame Ecken
#[derive(Default, Clone, Debug)]
pub struct Figure {
    pub vertices: Vec<Vertex>,
    pub skin: Vec<Skin>,
    pub clusters: Vec<PageCluster>,
    pub cluster_verts: Vec<u32>,
    pub cluster_tris: Vec<u32>,
    pub rt_indices: Vec<u32>,
    pub rt_materials: Vec<u32>,
    /// Formziele: Platz je Ecke, dann alle Ziele hintereinander
    pub morph_of: Vec<u32>,
    pub morphs: Vec<MorphEntry>,
}

impl Mesh {
    /// Aufteilen und schreiben. Liest sich danach mit [`Model::open`]
    pub fn save(&self, path: &Path) -> Result<Model> {
        let mut m = Model { info: self.info.clone(), reach: Reach::new(self), ..Default::default() };
        m.extra.clone_from(&self.extra);
        let mut bodies = vec![];
        if !self.skin.is_empty() {
            let (nodes, depth, clusters) = build::whole(self);
            (m.nodes, m.depth, m.grid) = (nodes, depth, Grid::new(self.info.min, self.info.max));
            m.figure = Figure {
                vertices: self.vertices.clone(),
                skin: self.skin.clone(),
                clusters,
                cluster_verts: self.cluster_verts.clone(),
                cluster_tris: self.cluster_tris.clone(),
                rt_indices: self.rt_indices.clone(),
                rt_materials: self.rt_materials.clone(),
                morph_of: self.morph_of.clone(),
                morphs: self.morphs.clone(),
            };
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
        let r = rays(self, &m.grid, &self.cut, &self.airy, self.leafy);
        m.levels = r.levels;
        m.info.rt_error = m.levels.first().map_or(0.0, |l| l.error);
        m.parts = r.parts.iter().map(PartInfo::new).collect();
        bodies.extend(r.parts.par_iter().map(RayPart::encode).collect::<Result<Vec<_>>>()?);
        m.write(path, &bodies)
    }
}

impl Model {
    /// Nur die Kopfdaten: Maße, Materialien, Knochen
    pub fn info(path: &Path) -> Result<MeshInfo> {
        Ok(Head::read(path)?.0.info)
    }
    pub fn open(path: &Path) -> Result<Self> {
        Self::read(path).with_context(|| format!("{} cannot be used", path.display()))
    }
    /// Nur behalten, was zum Nachlesen von Seiten und Strahlenteilen nötig ist
    pub fn slim(mut self) -> Self {
        (self.nodes, self.root, self.reach) = Default::default();
        (self.figure, self.extra) = Default::default();
        self
    }
    /// Seite holen und auspacken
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
    /// Dreiecke der Oberfläche, für Festkörper und Bewuchs
    pub fn surface(&self) -> Result<Vec<[Vec3; 3]>> {
        if !self.figure.vertices.is_empty() {
            let (v, t) = (&self.figure.vertices, &self.figure.rt_indices);
            return Ok(t.chunks_exact(3).map(|t| [0, 1, 2].map(|k| v[t[k] as usize].pos.into())).collect());
        }
        let Some(l) = self.levels.iter().find(|l| l.tris as usize <= self.solid()).or(self.levels.last()) else {
            return Ok(vec![]);
        };
        let parts: Vec<RayPart> =
            (l.first..l.first + l.count).into_par_iter().map(|p| self.part(p as usize)).collect::<Result<_>>()?;
        let one = |p: RayPart| {
            let at = p.places(&self.grid);
            p.tris.iter().map(|t| t.v.map(|i| at[i as usize])).collect::<Vec<_>>()
        };
        Ok(parts.into_iter().flat_map(one).collect())
    }
    /// So viele Dreiecke darf ein Festkörper haben
    fn solid(&self) -> usize {
        let (r, total) = (self.info.radius, self.info.source_tris);
        if r > 150.0 {
            (total / 2).clamp(2_000, 1_600_000)
        } else if r > 9.0 {
            (total / 2).clamp(2_000, 900_000)
        } else {
            (total / 4).clamp(14_000, 160_000)
        }
    }
}
