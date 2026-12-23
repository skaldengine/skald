//! Formziele (Morph Targets): Gesichter und alles, was sich ohne Knochen verformt. Gespeichert wird nur, was sich
//! bewegt. Mehrere Ecken können sich einen Platz teilen: ein Haar hängt so an der Haut unter seiner Wurzel.
use super::{Mesh, RawMesh};
use anyhow::{Result, ensure};
use bytemuck::{Pod, Zeroable};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Ecke, die kein Ziel bewegt
pub const STILL: u32 = u32::MAX;

/// Ein Ziel im Rohnetz: Verschiebung und Änderung der Normale je Platz
#[derive(Clone, Default, Debug, PartialEq)]
pub struct RawMorph {
    pub name: String,
    pub slots: Vec<u32>,
    pub pos: Vec<[f32; 3]>,
    pub normal: Vec<[f32; 3]>,
}

/// Alle Ziele eines Rohnetzes
#[derive(Clone, Default, Debug, PartialEq)]
pub struct RawMorphs {
    /// Platz je Ecke oder [`STILL`]. Leer, wenn es keine Ziele gibt.
    pub of: Vec<u32>,
    pub targets: Vec<RawMorph>,
}

/// Ein Ziel im fertigen Netz
#[derive(Clone, Serialize, Deserialize, Debug, Default, PartialEq)]
pub struct MorphTarget {
    pub name: String,
    pub first: u32,
    pub count: u32,
    /// Größte Verschiebung einer Achse in Metern, darauf beziehen sich die gespeicherten Zahlen
    pub reach: f32,
}

#[derive(Clone, Serialize, Deserialize, Debug, Default)]
pub struct MorphInfo {
    pub slots: u32,
    pub targets: Vec<MorphTarget>,
    pub(super) lens: [usize; 2],
}

/// Ein bewegter Platz eines Ziels, Gegenstück in `shaders/morph.slang`:
/// Platz (22 Bit) und Normale x (10), Ort x und y (16, 16), Ort z (12), Normale y und z (10, 10)
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default, Debug, PartialEq)]
pub struct MorphEntry(pub [u32; 3]);

impl MorphEntry {
    fn pack(slot: u32, pos: [f32; 3], normal: [f32; 3], reach: f32) -> Self {
        let s = |v: f32, bits: u32| {
            let top = ((1u32 << (bits - 1)) - 1) as f32;
            (v.clamp(-1.0, 1.0) * top).round() as i32 as u32 & ((1 << bits) - 1)
        };
        let (p, n) = (pos.map(|v| v / reach), normal.map(|v| v * 0.5));
        Self([
            slot | s(n[0], 10) << 22,
            s(p[0], 16) | s(p[1], 16) << 16,
            s(p[2], 12) | s(n[1], 10) << 12 | s(n[2], 10) << 22,
        ])
    }
    pub fn slot(self) -> u32 {
        self.0[0] & 0x3f_ffff
    }
    pub fn pos(self, reach: f32) -> [f32; 3] {
        let g = |w: u32, at: u32, bits: u32| {
            ((w << (32 - bits - at)) as i32 >> (32 - bits)) as f32 / ((1u32 << (bits - 1)) - 1) as f32 * reach
        };
        [g(self.0[1], 0, 16), g(self.0[1], 16, 16), g(self.0[2], 0, 12)]
    }
}

impl RawMorphs {
    pub fn check(&self, verts: usize) -> Result<()> {
        ensure!(self.of.is_empty() || self.of.len() == verts, "the morph targets do not fit the vertices");
        let slots = self.slots();
        ensure!(slots < 1 << 22, "morph targets may move at most 4 million vertices");
        for t in &self.targets {
            ensure!(
                t.pos.len() == t.slots.len() && t.normal.len() == t.slots.len(),
                "morph target '{}' is incomplete",
                t.name
            );
            ensure!(t.slots.iter().all(|s| (*s as usize) < slots), "morph target '{}' moves unknown vertices", t.name);
            let fine = t.pos.iter().chain(&t.normal).flatten().all(|v| v.is_finite());
            ensure!(fine, "morph target '{}' has invalid values (NaN)", t.name);
        }
        Ok(())
    }
    fn slots(&self) -> usize {
        self.of.iter().filter(|s| **s != STILL).max().map_or(0, |m| *m as usize + 1)
    }
    /// Plätze mit gleicher Bewegung zusammenlegen, reglose Ecken freigeben
    pub(super) fn tidy(&mut self) {
        let mut moves: Vec<Vec<u32>> = vec![vec![]; self.slots()];
        for (k, t) in self.targets.iter().enumerate() {
            for ((s, p), n) in t.slots.iter().zip(&t.pos).zip(&t.normal) {
                if p.iter().any(|v| v.abs() > 1e-6) || n.iter().any(|v| v.abs() > 2e-3) {
                    moves[*s as usize].push(k as u32);
                    moves[*s as usize].extend(p.iter().chain(n).map(|v| v.to_bits()));
                }
            }
        }
        let (mut seen, mut to) = (HashMap::new(), vec![STILL; moves.len()]);
        for (s, m) in moves.into_iter().enumerate().filter(|(_, m)| !m.is_empty()) {
            let new = seen.len() as u32;
            to[s] = *seen.entry(m).or_insert(new);
        }
        self.of.iter_mut().filter(|s| **s != STILL).for_each(|s| *s = to[*s as usize]);
        for t in &mut self.targets {
            let mut done = vec![false; seen.len()];
            let mut new = RawMorph { name: std::mem::take(&mut t.name), ..Default::default() };
            for (k, s) in t.slots.iter().enumerate() {
                let n = to[*s as usize];
                if n != STILL && !std::mem::replace(&mut done[n as usize], true) {
                    new.slots.push(n);
                    new.pos.push(t.pos[k]);
                    new.normal.push(t.normal[k]);
                }
            }
            *t = new;
        }
    }
    /// Je Ecke `K` Zahlen, deren Unterschied zeigt, wie verschieden sich zwei Ecken bewegen: die Bewegungen aller
    /// Ziele auf zufällige Richtungen projiziert. Der Vereinfacher erhält damit Lidfalten und Mundwinkel.
    pub(super) fn features<const K: usize>(&self) -> Vec<[f32; K]> {
        let mut sum = vec![[0f32; K]; self.slots()];
        let mut seed = 0x9e37_79b9u32;
        for t in &self.targets {
            let dir: [[f32; 3]; K] = std::array::from_fn(|_| {
                std::array::from_fn(|_| {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    if seed >> 31 == 0 { 1.0 } else { -1.0 }
                })
            });
            for (s, p) in t.slots.iter().zip(&t.pos) {
                for (a, d) in sum[*s as usize].iter_mut().zip(&dir) {
                    *a += (p[0] * d[0] + p[1] * d[1] + p[2] * d[2]) / (K as f32).sqrt();
                }
            }
        }
        self.of.iter().map(|s| sum.get(*s as usize).copied().unwrap_or([0.0; K])).collect()
    }
    fn pack(&self) -> (MorphInfo, Vec<MorphEntry>) {
        let mut info = MorphInfo { slots: self.slots() as u32, ..Default::default() };
        let mut data = vec![];
        for t in &self.targets {
            let reach = t.pos.iter().flatten().fold(1e-6f32, |a, v| a.max(v.abs()));
            info.targets.push(MorphTarget {
                name: t.name.clone(),
                first: data.len() as u32,
                count: t.slots.len() as u32,
                reach,
            });
            // Nach Platz geordnet, damit der Schreibzugriff auf der Karte zusammenhängt
            let mut order: Vec<usize> = (0..t.slots.len()).collect();
            order.sort_by_key(|i| t.slots[*i]);
            data.extend(order.iter().map(|i| MorphEntry::pack(t.slots[*i], t.pos[*i], t.normal[*i], reach)));
        }
        (info, data)
    }
}

impl Mesh {
    /// Ziele aus dem Rohnetz übernehmen. Danach wandern die Plätze in `morph_of` mit ihren Ecken mit.
    pub(super) fn take_morphs(&mut self, raw: &mut RawMesh) -> Option<MorphInfo> {
        if raw.morphs.targets.is_empty() {
            return None;
        }
        let (info, data) = raw.morphs.pack();
        (self.morph_of, self.morphs) = (std::mem::take(&mut raw.morphs.of), data);
        Some(info)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(name: &str, slots: &[u32], pos: &[[f32; 3]]) -> RawMorph {
        RawMorph { name: name.into(), slots: slots.into(), pos: pos.into(), normal: vec![[0.0, 0.5, -1.5]; pos.len()] }
    }

    #[test]
    fn entries_keep_their_values() {
        let e = MorphEntry::pack(4_000_000, [0.03, -0.0123, -0.02], [0.0, 0.0, -2.0], 0.03);
        assert_eq!(e.slot(), 4_000_000);
        let near = e.pos(0.03).iter().zip([0.03, -0.0123, -0.02]).all(|(a, b)| (a - b).abs() < 2e-5);
        assert!(near, "{:?}", e.pos(0.03));
    }

    #[test]
    fn equal_movement_shares_a_slot() {
        let mut m = RawMorphs {
            of: vec![0, 1, 2, STILL, 3],
            targets: vec![
                target("a", &[0, 1, 2], &[[0.1; 3], [0.1; 3], [0.2; 3]]),
                target("b", &[0, 1], &[[0.3; 3]; 2]),
            ],
        };
        m.check(5).unwrap();
        m.tidy();
        // 0 und 1 bewegen sich gleich, 3 gar nicht
        assert_eq!(m.of, [0, 0, 1, STILL, STILL]);
        assert_eq!((m.targets[0].slots.len(), m.targets[1].slots.len()), (2, 1));
        let f = m.features::<4>();
        assert!(f[0] == f[1] && f[0] != f[2] && f[3] == [0.0; 4]);
    }

    #[test]
    fn broken_targets_are_errors() {
        let bad = RawMorphs { of: vec![0], targets: vec![target("a", &[1], &[[0.1; 3]])] };
        assert!(bad.check(1).is_err());
        let nan = RawMorphs { of: vec![0], targets: vec![target("a", &[0], &[[f32::NAN; 3]])] };
        assert!(nan.check(1).is_err());
    }
}
