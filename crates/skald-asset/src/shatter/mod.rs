//! Modelle in Bruchstücke zerlegen: Voronoi-Zellen in einem verzerrten Raum, mit geschlossenen, rauen Bruchflächen, und
//! die Nachbarschaften, an denen die Stücke zusammenhalten.
mod bond;
mod cells;
mod clay;
mod cut;
mod desc;
mod pattern;
mod sheet;
mod solid;
#[cfg(test)]
mod tests;

pub use desc::{BreakDesc, Pattern, Stuff};

use crate::{RawMesh, Vertex, mesh::loose_parts};
use anyhow::{Result, bail};
use glam::{DVec3, Vec3};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use solid::{Solid, from_mesh, refine, to_mesh};

/// Erhöhen, wenn dieselbe Beschreibung andere Stücke ergibt
pub const SHATTER_VERSION: u32 = 3;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Shard {
    /// Schwerpunkt in den Achsen des Modells. Das Netz des Stücks liegt dort im Ursprung
    pub mid: Vec3,
    /// m³
    pub volume: f32,
    /// Ecken der Hülle, vom Schwerpunkt aus
    pub hull: Vec<Vec3>,
    pub low: f32,
    pub radius: f32,
}
/// Zwei Stücke, die aneinander halten
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Bond {
    pub a: u32,
    pub b: u32,
    /// m²
    pub area: f32,
    pub at: Vec3,
    /// Von a nach b, quer zur Fläche
    pub dir: Vec3,
    /// Holz: Richtung der Maserung an dieser Stelle, sonst null
    #[serde(default, skip_serializing_if = "none")]
    pub grain: Vec3,
}
fn none(v: &Vec3) -> bool {
    *v == Vec3::ZERO
}
/// Was das Spiel über die Stücke wissen muss
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Shards {
    pub kind: Stuff,
    pub strength: f32,
    pub density: f32,
    pub anchor: f32,
    pub pieces: Vec<Shard>,
    pub bonds: Vec<Bond>,
}

/// Ein Stück, bevor es ein Netz wird
struct Piece {
    s: Solid,
    /// Loses Teil und Zelle, aus denen es kommt
    from: (usize, usize),
    /// Maserung von Holz, sonst null
    grain: Vec3,
    mid: DVec3,
    volume: f64,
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

/// Rauminhalt und Schwerpunkt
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
    // Offene Blätter haben keinen Rauminhalt, dann hilft die Fläche weiter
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

/// Die äußersten Ecken in viele Richtungen: reicht für eine gute Hülle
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
    /// Bruchstücke als eigene Netze und wie sie zusammenhängen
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
        let inside = match materials.iter().position(|m| d.inside.is_empty() || *m == d.inside) {
            Some(i) => i,
            None => {
                materials.push(d.inside.clone());
                materials.len() - 1
            }
        } as u32;
        let lumps = from.lumps(d);
        let share = cells::share(&lumps, d.pieces);
        let mut pieces: Vec<Piece> =
            lumps.into_par_iter().zip(share).enumerate().flat_map(|(k, (s, n))| cells::cells(s, n, k, d)).collect();
        // Krümel, die beim Schneiden abfallen, sind keine eigenen Stücke wert
        let all: f64 = pieces.iter().map(|p| p.volume).sum();
        pieces.retain(|p| p.volume > all * 1e-4);
        if pieces.len() < 2 {
            bail!("the model does not fall into pieces, raise 'pieces' or check that its surface is closed");
        }
        let bonds = bond::bonds(&pieces, d.gap as f64);
        let done: Vec<(RawMesh, Shard)> = pieces
            .par_iter()
            .map(|p| {
                let seen = sheet.map(|t| t.seen(&p.s, inside));
                let mut m = to_mesh(seen.as_ref().unwrap_or(&p.s), &materials, inside);
                let mid = p.mid.as_vec3();
                m.vertices.iter_mut().for_each(|v| v.pos = (Vec3::from(v.pos) - mid).into());
                let radius = m.vertices.iter().map(|v| Vec3::from(v.pos).length()).fold(0.0, f32::max);
                let held = d.framed && sheet.is_some_and(|t| t.at_rim(&p.s));
                // Tiefer geht es nicht: So hält das Stück, gleich wo es sitzt
                let low = if held { f32::MIN } else { bounds(&p.s).0.y as f32 };
                let s = Shard { mid, volume: p.volume as f32, hull: hull(&m.vertices), low, radius };
                (m, s)
            })
            .collect();
        let (meshes, pieces) = done.into_iter().unzip();
        let density = if d.density > 0.0 { d.density } else { d.kind.density() };
        Ok((meshes, Shards { kind: d.kind, strength: d.strength, density, anchor: d.anchor, pieces, bonds }))
    }
    /// Lose Teile des Netzes, kleine hängen am nächsten großen. Ohne `parts` ist alles ein Teil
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

/// Oberfläche fein genug für raue Kanten
fn fine(s: Solid, cell: f64) -> Solid {
    refine(s, (cell * 0.3).max(0.004))
}
