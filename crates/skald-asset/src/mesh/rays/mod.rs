mod cells;
mod part;

pub use part::{RayPart, RayTri};

use super::{Cluster, Mesh, MeshInfo, paged::Grid};
use cells::{Cells, Tri};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

const PART: usize = 20_000;
const FINE: f32 = 0.002;
const STEP: f32 = 3.0;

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

fn budget(info: &MeshInfo, leafy: bool) -> usize {
    let total = info.source_tris;
    if leafy {
        return (total / 4).clamp(2_000, 160_000);
    }
    total.min(if info.radius > 150.0 { 9_000_000 } else { 1_500_000 })
}

fn errors(m: &Mesh, airy: &[bool], leafy: bool) -> Vec<(f32, usize)> {
    let mut all: Vec<(f32, f32, usize)> = solid(m, airy).map(|c| (c.lod_error, c.parent_error, c.tris())).collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let tris = |e: f32| all.iter().take_while(|c| c.0 <= e).filter(|c| c.1 > e).map(|c| c.2).sum::<usize>();
    let (most, least) = (budget(&m.info, leafy), tris(f32::MAX.next_down()));
    let most = if least > most { least + least / 2 } else { most };
    let mut e = FINE.min(m.info.radius * 0.004);
    while tris(e) > most {
        e *= 1.25;
    }
    let mut out = vec![(e, tris(e))];
    while out.last().unwrap().1 > 300 && e < m.info.radius * 0.15 {
        e *= STEP;
        let n = tris(e);
        if n * 10 < out.last().unwrap().1 * 7 {
            out.push((e, n));
        }
    }
    out
}

fn solid<'a>(m: &'a Mesh, airy: &'a [bool]) -> impl Iterator<Item = &'a Cluster> {
    m.clusters.iter().filter(|c| airy.get(c.material() as usize) != Some(&true))
}

pub fn rays(m: &Mesh, grid: &Grid, cut: &[bool], airy: &[bool], leafy: bool) -> Rays {
    let wish = errors(m, airy, leafy);
    let split = wish.iter().take_while(|w| w.1 > PART).count();
    let split = if split > 0 { (split + 1).min(wish.len()) } else { 0 };
    let mut verts = m.vertices.clone();
    let tris: Vec<Vec<Tri>> = wish.iter().map(|w| level(m, airy, w.0)).collect();
    let (fine, coarse) = tris.split_at(split);
    let mut out = Rays::default();
    if !fine.is_empty() {
        let mut c = Cells { verts: &mut verts, eps: grid.step * 2.0, most: PART, out: vec![] };
        c.split(fine.to_vec(), 0);
        let cells = c.out;
        for (k, w) in wish[..split].iter().enumerate() {
            let of: Vec<&Vec<Tri>> = cells.iter().map(|c| &c[k]).collect();
            out.push(w.0, of.par_iter().map(|t| RayPart::new(&verts, t, grid, cut)).collect());
        }
    }
    for (w, t) in wish[split..].iter().zip(coarse) {
        out.push(w.0, vec![RayPart::new(&verts, t, grid, cut)]);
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
fn level(m: &Mesh, airy: &[bool], error: f32) -> Vec<Tri> {
    let cut = solid(m, airy).filter(|c| c.in_cut(error));
    cut.flat_map(|c| (0..c.tris()).map(|t| Tri { v: m.corners(c, t), m: c.material() })).collect()
}
