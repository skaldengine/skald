//! Zahlenfelder eines Netzteils lesen: Lage, Normalen, UV, Farben, Gelenke.
use anyhow::{Context, Result, ensure};
use glam::Vec3;
use serde_json::Value;
use skald_asset::gltf::{Doc, index};
use std::collections::BTreeSet;

/// Werte aller Ecken hintereinander, `width` je Ecke
pub struct Field {
    pub width: usize,
    pub v: Vec<f64>,
}
impl Field {
    /// Fehlende Achsen sind 0
    pub fn vec(&self, i: usize) -> Vec3 {
        let at = |k| if k < self.width { self.v[i * self.width + k] as f32 } else { 0.0 };
        Vec3::from(std::array::from_fn(at))
    }
}
pub struct Fields<'a> {
    doc: &'a Doc,
    part: &'a Value,
    /// Anzahl der Ecken
    pub n: usize,
    pub pos: Vec<[f32; 3]>,
}
impl<'a> Fields<'a> {
    pub fn open(doc: &'a Doc, part: &'a Value) -> Result<Self> {
        let pos = doc.vecs::<3>(index(&part["attributes"]["POSITION"]).context("a mesh has no positions")?)?;
        Ok(Self { doc, part, n: pos.len(), pos })
    }
    pub fn read(&self, k: &str) -> Result<Option<Field>> {
        let Some(a) = index(&self.part["attributes"][k]) else { return Ok(None) };
        let (width, v) = self.doc.read(a)?;
        ensure!(v.len() >= width * self.n, "{k} has too few values");
        Ok(Some(Field { width, v }))
    }
    /// Ecken aller Dreiecke, Streifen und Fächer aufgelöst. `None`: das Netzteil hat keine Dreiecke.
    pub fn triangles(&self, notes: &mut BTreeSet<String>) -> Result<Option<Vec<u32>>> {
        let idx: Vec<u32> = match index(&self.part["indices"]) {
            Some(a) => self.doc.read(a)?.1.iter().map(|x| *x as u32).collect(),
            None => (0..self.n as u32).collect(),
        };
        ensure!(idx.iter().all(|i| (*i as usize) < self.n), "an index points outside the mesh");
        Ok(Some(match index(&self.part["mode"]).unwrap_or(4) {
            4 => idx[..idx.len() / 3 * 3].to_vec(),
            5 => idx
                .windows(3)
                .enumerate()
                .flat_map(|(k, w)| if k % 2 == 0 { [w[0], w[1], w[2]] } else { [w[1], w[0], w[2]] })
                .collect(),
            6 => idx.get(1..).unwrap_or(&[]).windows(2).flat_map(|w| [w[0], w[1], idx[0]]).collect(),
            _ => {
                notes.insert("Points and lines are ignored".into());
                return Ok(None);
            }
        }))
    }
}
