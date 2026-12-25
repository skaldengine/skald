mod bond;
mod cells;
mod clay;
mod cut;
mod desc;
pub mod frame;
mod guess;
mod pattern;
mod sheet;
mod solid;
#[cfg(test)]
mod tests;

pub use desc::{BreakDesc, Grade, PartDesc, Pattern, Stuff};
pub use guess::Guess;

use crate::{RawMesh, Vertex, mesh::loose_parts};
use anyhow::{Result, bail};
use glam::{DVec3, Vec3};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use solid::{Solid, from_mesh, refine, to_mesh};

pub const SHATTER_VERSION: u32 = 3;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Shard {
    pub mid: Vec3,
    pub volume: f32,
    pub hull: Vec<Vec3>,
    pub low: f32,
    pub radius: f32,
    #[serde(default, skip_serializing_if = "base")]
    pub grade: u16,
}
fn base(g: &u16) -> bool {
    *g == 0
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Bond {
    pub a: u32,
    pub b: u32,
    pub area: f32,
    pub at: Vec3,
    pub dir: Vec3,
    #[serde(default, skip_serializing_if = "none")]
    pub grain: Vec3,
}
fn none(v: &Vec3) -> bool {
    *v == Vec3::ZERO
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Shards {
    pub kind: Stuff,
    pub strength: f32,
    pub density: f32,
    pub anchor: f32,
    pub pieces: Vec<Shard>,
    pub bonds: Vec<Bond>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub grades: Vec<Grade>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub margin: Option<f32>,
}
impl Shards {
    pub fn grade(&self, piece: usize) -> Grade {
        let own = self.pieces.get(piece).and_then(|p| self.grades.get((p.grade as usize).wrapping_sub(1)));
        own.copied().unwrap_or(Grade { kind: self.kind, strength: self.strength, density: self.density })
    }
    pub fn weight(&self, piece: usize) -> f32 {
        self.pieces[piece].volume * self.grade(piece).density
    }
}

struct Piece {
    s: Solid,
    from: (usize, usize),
    grain: Vec3,
    mid: DVec3,
    volume: f64,
    grade: u16,
}

pub(crate) struct Dice(u64);
impl Dice {
    pub fn new(seed: u32, k: usize) -> Self {
        Self(((seed as u64 + 1) * 0x9E37_79B9_7F4A_7C15) ^ ((k as u64 + 7) * 0xD1B5_4A32_D192_ED03))
    }
    pub fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn weigh(s: &Solid) -> (f64, DVec3) {
    let base = s.first().map_or(DVec3::ZERO, |t| t.v[0].o);
    let (mut v, mut m) = (0.0, DVec3::ZERO);
    for t in s {
        let [a, b, c] = t.v.map(|c| c.o - base);
        let x = a.dot(b.cross(c)) / 6.0;
        v += x;
        m += (a + b + c) * (x / 4.0);
    }
    let (lo, hi) = bounds(s);
    let size = hi - lo;
    if v < size.x.max(1e-3) * size.y.max(1e-3) * size.z.max(1e-3) * 1e-3 {
        let area: f64 = s.iter().map(|t| t.area()).sum();
        let mid = s.iter().fold(DVec3::ZERO, |m, t| m + t.mid() * t.area()) / area.max(1e-12);
        return (area * 0.004, mid);
    }
    (v, base + (m / v).clamp(lo - base, hi - base))
}
fn bounds(s: &Solid) -> (DVec3, DVec3) {
    let v = s.iter().flat_map(|t| &t.v);
    v.fold((DVec3::MAX, DVec3::MIN), |(l, h), c| (l.min(c.o), h.max(c.o)))
}

fn hull(m: &[Vertex]) -> Vec<Vec3> {
    let mut out: Vec<Vec3> = vec![];
    for k in 0..42 {
        let y = 1.0 - (k as f32 + 0.5) / 21.0;
        let (s, c) = (k as f32 * 2.399_963).sin_cos();
        let d = Vec3::new(c, 0.0, s) * (1.0 - y * y).sqrt() + Vec3::Y * y;
        let far = m.iter().map(|v| Vec3::from(v.pos)).max_by(|a, b| a.dot(d).total_cmp(&b.dot(d)));
        out.extend(far.filter(|p| out.iter().all(|o| o.distance_squared(*p) > 1e-6)));
    }
    out
}

impl RawMesh {
    pub fn shatter(&self, d: &BreakDesc) -> Result<(Vec<RawMesh>, Shards)> {
        if self.indices.is_empty() || !self.bones.is_empty() {
            bail!("only a rigid model with triangles can break");
        }
        let (thick, sheet) = match d.sheet > 0.0 {
            true => Some(sheet::thicken(self, d.sheet)).unzip(),
            false => (None, None),
        };
        let from = thick.as_ref().unwrap_or(self);
        let mut materials = from.materials.clone();
        if let Some(m) = d.of.keys().find(|m| !self.materials.contains(m)) {
            bail!("'of.{m}': the model has no such material. It has: {}", self.materials.join(", "));
        }
        let mut inside = |d: &BreakDesc| match materials.iter().position(|m| d.inside.is_empty() || *m == d.inside) {
            Some(i) => i as u32,
            None => {
                materials.push(d.inside.clone());
                materials.len() as u32 - 1
            }
        };
        let descs: Vec<BreakDesc> = std::iter::once(d.part("")).chain(d.of.keys().map(|m| d.part(m))).collect();
        let inner: Vec<u32> = descs.iter().map(&mut inside).collect();
        let lumps = from.lumps(d);
        let grades: Vec<u16> = lumps.iter().map(|s| from.mostly(s, d)).collect();
        let share = cells::share(&lumps, d.pieces);
        let mut pieces: Vec<Piece> = (lumps.into_par_iter().zip(share).zip(grades).enumerate())
            .flat_map(|(k, ((s, n), g))| cells::cells(s, n, k, &descs[g as usize], g))
            .collect();
        let all: f64 = pieces.iter().map(|p| p.volume).sum();
        pieces.retain(|p| p.volume > all * 1e-4);
        if pieces.len() < 2 {
            bail!("the model does not fall into pieces, raise 'pieces' or check that its surface is closed");
        }
        let bonds = bond::bonds(&pieces, d.gap as f64);
        let done: Vec<(RawMesh, Shard)> = pieces
            .par_iter()
            .map(|p| {
                let inside = inner[p.grade as usize];
                let seen = sheet.map(|t| t.seen(&p.s, inside));
                let mut m = to_mesh(seen.as_ref().unwrap_or(&p.s), &materials, inside);
                let mid = p.mid.as_vec3();
                m.vertices.iter_mut().for_each(|v| v.pos = (Vec3::from(v.pos) - mid).into());
                let radius = m.vertices.iter().map(|v| Vec3::from(v.pos).length()).fold(0.0, f32::max);
                let held = d.framed && sheet.is_some_and(|t| t.at_rim(&p.s));
                let low = if held { f32::MIN } else { bounds(&p.s).0.y as f32 };
                let s = Shard { mid, volume: p.volume as f32, hull: hull(&m.vertices), low, radius, grade: p.grade };
                (m, s)
            })
            .collect();
        let (meshes, pieces) = done.into_iter().unzip();
        let Grade { kind, strength, density } = d.grade();
        let grades = descs[1..].iter().map(|d| d.grade()).collect();
        let margin = d.building.then_some(d.margin);
        Ok((meshes, Shards { kind, strength, density, anchor: d.anchor, pieces, bonds, grades, margin }))
    }
    fn mostly(&self, s: &Solid, d: &BreakDesc) -> u16 {
        if d.of.is_empty() {
            return 0;
        }
        let mut area = vec![0.0; self.materials.len()];
        s.iter().for_each(|t| area[t.mat as usize] += t.area());
        let most = (0..area.len()).max_by(|a, b| area[*a].total_cmp(&area[*b]).then(b.cmp(a)));
        let k = most.and_then(|m| d.of.keys().position(|n| *n == self.materials[m]));
        k.map_or(0, |k| k as u16 + 1)
    }
    fn lumps(&self, d: &BreakDesc) -> Vec<Solid> {
        let all = 0..self.tri_material.len();
        if !d.parts {
            return vec![from_mesh(self, all)];
        }
        let part = loose_parts(&self.indices, &self.vertices);
        let mut out: Vec<Solid> = vec![vec![]; part.iter().max().map_or(0, |m| m + 1)];
        for (t, k) in all.zip(part) {
            out[k].extend(from_mesh(self, t..t + 1));
        }
        let mut by_size: Vec<(f64, Solid)> = out.into_iter().map(|s| (weigh(&s).0, s)).collect();
        by_size.sort_by(|a, b| b.0.total_cmp(&a.0));
        let keep = by_size.len().min(d.pieces);
        let rest = by_size.split_off(keep);
        let boxes: Vec<_> = by_size.iter().map(|s| bounds(&s.1)).collect();
        for (_, s) in rest {
            let m = weigh(&s).1;
            let gap = |b: &(DVec3, DVec3)| m.distance_squared(m.clamp(b.0, b.1));
            let k = (0..keep).min_by(|a, b| gap(&boxes[*a]).total_cmp(&gap(&boxes[*b]))).unwrap_or(0);
            by_size[k].1.extend(s);
        }
        by_size.into_iter().map(|s| s.1).collect()
    }
}

fn fine(s: Solid, cell: f64) -> Solid {
    refine(s, (cell * 0.3).max(0.004))
}
