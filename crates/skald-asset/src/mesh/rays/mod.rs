mod cells;
mod part;
#[cfg(test)]
mod tests;

pub use part::{RayPart, RayTri};

use super::{Cluster, Mesh, MeshInfo, paged::Grid};
use cells::{Cells, Tri};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

const PART: usize = 20_000;
const PLANT: usize = 160_000;
const SMALL_PLANT: usize = 24_000;
const FINE: f32 = 0.002;
const STEP: f32 = 3.0;
const DRAWN: f32 = 4.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RayLevel {
    pub error: f32,
    pub first: u32,
    pub count: u32,
    pub tris: u32,
}
#[derive(Default)]
pub struct Rays {
    pub levels: Vec<RayLevel>,
    pub parts: Vec<RayPart>,
}

struct Wish {
    error: f32,
    leaves: f32,
    tris: usize,
}

struct Kind(Vec<(f32, f32, usize)>);
impl Kind {
    fn new<'a>(of: impl Iterator<Item = &'a Cluster>) -> Self {
        let mut all: Vec<_> = of.map(|c| (c.lod_error, c.parent_error, c.tris())).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        Self(all)
    }
    fn tris(&self, e: f32) -> usize {
        self.0.iter().take_while(|c| c.0 <= e).filter(|c| c.1 > e).map(|c| c.2).sum()
    }
    fn fit(&self, mut e: f32, most: usize) -> f32 {
        let least = self.tris(f32::MAX.next_down());
        let most = if least > most { least + least / 2 } else { most };
        while self.tris(e) > most {
            e *= 1.25;
        }
        e
    }
}

fn budget(info: &MeshInfo) -> usize {
    info.source_tris.min(if info.radius > 150.0 { 9_000_000 } else { 1_500_000 })
}

fn wishes(m: &Mesh) -> Vec<Wish> {
    let (leaves, body): (Vec<_>, Vec<_>) = solid(m).partition(|c| is_leaf(m, c));
    let all = Kind::new(solid(m));
    let [leaves, body] = [leaves, body].map(|c| Kind::new(c.into_iter()));
    let fine = FINE.min(m.info.radius * 0.004);
    let least = all.fit(fine, (m.info.source_tris / 4).clamp(SMALL_PLANT, PLANT));
    let mut e = match (body.0.is_empty(), m.leaves.is_empty()) {
        (true, _) => least,
        (_, true) => body.fit(fine, budget(&m.info)),
        _ => fine,
    };
    let wish = |e: f32, leaf: f32| Wish { error: e, leaves: leaf, tris: body.tris(e) + leaves.tris(leaf) };
    let mut out = vec![wish(e, least)];
    while out.last().unwrap().tris > 300 && e < m.info.radius * 0.15 {
        e *= STEP;
        let next = wish(e, (e * DRAWN).max(least));
        if next.tris * 10 < out.last().unwrap().tris * 7 {
            out.push(next);
        }
    }
    out
}

fn is_leaf(m: &Mesh, c: &Cluster) -> bool {
    m.leaves.get(c.material() as usize) == Some(&true)
}
fn solid(m: &Mesh) -> impl Iterator<Item = &Cluster> {
    m.clusters.iter().filter(|c| m.airy.get(c.material() as usize) != Some(&true))
}

pub fn rays(m: &Mesh, grid: &Grid) -> Rays {
    let wish = wishes(m);
    let split = wish.iter().take_while(|w| w.tris > PART).count();
    let split = if split > 0 { (split + 1).min(wish.len()) } else { 0 };
    let mut verts = m.vertices.clone();
    let tris: Vec<Vec<Tri>> = wish.iter().map(|w| level(m, w)).collect();
    let (fine, coarse) = tris.split_at(split);
    let mut out = Rays::default();
    if !fine.is_empty() {
        let mut c = Cells { verts: &mut verts, eps: grid.step * 2.0, most: PART, out: vec![] };
        c.split(fine.to_vec(), 0);
        let cells = c.out;
        for (k, w) in wish[..split].iter().enumerate() {
            let of: Vec<&Vec<Tri>> = cells.iter().map(|c| &c[k]).collect();
            out.push(w.error, of.par_iter().map(|t| RayPart::new(&verts, t, grid, &m.cut)).collect());
        }
    }
    for (w, t) in wish[split..].iter().zip(coarse) {
        out.push(w.error, vec![RayPart::new(&verts, t, grid, &m.cut)]);
    }
    out
}
impl Rays {
    fn push(&mut self, error: f32, parts: Vec<RayPart>) {
        let tris = parts.iter().map(|p| p.tris.len() as u32).sum();
        self.levels.push(RayLevel { error, first: self.parts.len() as u32, count: parts.len() as u32, tris });
        self.parts.extend(parts);
    }
}
fn level(m: &Mesh, w: &Wish) -> Vec<Tri> {
    let cut = solid(m).filter(|c| c.in_cut(if is_leaf(m, c) { w.leaves } else { w.error }));
    cut.flat_map(|c| (0..c.tris()).map(|t| Tri { v: m.corners(c, t), m: c.material() })).collect()
}
