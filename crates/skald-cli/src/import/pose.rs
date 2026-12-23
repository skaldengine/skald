//! Häute der Datei: wo jede Ecke in der gezeigten Haltung liegt und an welchen Knochen sie hängt.
use super::{fields::Fields, part::Scene};
use crate::skin::weights;
use anyhow::{Context, Result, ensure};
use glam::Mat4;
use skald_asset::Skin;
use skald_read::gltf::{Doc, Node, index};
use std::collections::{BTreeSet, HashMap};

/// Gelenke einer Haut als Knoten der Szene, dazu ihre inversen Grundhaltungen
type Joints = (Vec<usize>, Vec<Mat4>);

pub struct Skins {
    pub all: HashMap<usize, Joints>,
    /// Gelenke aller Häute, die in der Szene vorkommen
    pub used: BTreeSet<usize>,
}
impl Skins {
    pub fn read(doc: &Doc, nodes: &[Node]) -> Result<Self> {
        let mut s = Self { all: HashMap::new(), used: BTreeSet::new() };
        let at: HashMap<usize, usize> = nodes.iter().enumerate().map(|(k, n)| (n.index, k)).collect();
        for k in nodes.iter().filter(|n| n.mesh.is_some()).filter_map(|n| n.skin) {
            let x = doc.list("skins").get(k).context("the skin is missing in the file")?;
            let ids: Vec<usize> = x["joints"]
                .as_array()
                .context("the skin has no joints")?
                .iter()
                .map(|j| index(j).and_then(|j| at.get(&j).copied()).context("a joint is not part of the scene"))
                .collect::<Result<_>>()?;
            let inv = match index(&x["inverseBindMatrices"]) {
                Some(a) => doc.vecs::<16>(a)?.iter().map(Mat4::from_cols_array).collect(),
                None => vec![Mat4::IDENTITY; ids.len()],
            };
            ensure!(inv.len() >= ids.len(), "Skin {k}: too few inverse bind matrices");
            s.used.extend(&ids);
            s.all.insert(k, (ids, inv));
        }
        Ok(s)
    }
}

/// Lage und Knochen aller Ecken eines Netzteils
pub struct Pose {
    pub place: Vec<Mat4>,
    /// Leer ohne Skelett
    pub skin: Vec<Skin>,
}
impl Scene<'_> {
    /// Lage jeder Ecke: vom Knoten `at` und dem Abzug `by` oder aus den Gelenken in ihrer Haltung
    pub fn pose(&self, at: usize, by: &Mat4, f: &Fields) -> Result<Pose> {
        let node = &self.nodes[at];
        let rest = Skin { joints: [self.holder(at), 0, 0, 0], weights: [255, 0, 0, 0] };
        let mut p = Pose {
            place: vec![self.base * self.fixed.unwrap_or(node.global * *by); f.n],
            skin: vec![rest; if self.rigged { f.n } else { 0 }],
        };
        let Some((ids, inv)) = node.skin.and_then(|s| self.skins.all.get(&s)) else { return Ok(p) };
        let mats: Vec<Mat4> = ids.iter().zip(inv).map(|(j, i)| self.base * self.nodes[*j].global * *i).collect();
        for (i, w) in influences(f, ids.len())?.iter_mut().enumerate().filter(|(_, w)| !w.is_empty()) {
            let sum: f32 = w.iter().map(|w| w.1).sum();
            p.place[i] = w.iter().fold(Mat4::ZERO, |m, (j, k)| m + mats[*j] * (*k / sum));
            w.sort_by(|a, b| b.1.total_cmp(&a.1));
            if let Some(s) = p.skin.get_mut(i) {
                let four: [(usize, f32); 4] = std::array::from_fn(|k| w.get(k).copied().unwrap_or((w[0].0, 0.0)));
                let joints = four.map(|f| self.bone[&ids[f.0]] as u8);
                *s = Skin { joints, weights: weights(four.map(|f| f.1)) };
            }
        }
        Ok(p)
    }
    /// Starre Teile an einem Knochen gehen mit ihm mit
    fn holder(&self, at: usize) -> u8 {
        let mut hold = Some(at);
        while let Some(h) = hold.filter(|h| !self.bone.contains_key(h)) {
            hold = self.nodes[h].parent;
        }
        hold.map_or(0, |h| self.bone[&h] as u8)
    }
}
/// Je Ecke alle Gelenke mit Gewicht, bis zu 16
fn influences(f: &Fields, joints: usize) -> Result<Vec<Vec<(usize, f32)>>> {
    let mut w = vec![vec![]; f.n];
    for s in 0..4 {
        let (Some(j), Some(v)) = (f.read(&format!("JOINTS_{s}"))?, f.read(&format!("WEIGHTS_{s}"))?) else { break };
        ensure!(j.width == 4 && v.width == 4, "Every vertex needs four joints");
        for i in 0..f.n * 4 {
            ensure!((j.v[i] as usize) < joints, "a joint points outside the skin");
            if v.v[i] > 0.0 {
                w[i / 4].push((j.v[i] as usize, v.v[i] as f32));
            }
        }
    }
    Ok(w)
}
