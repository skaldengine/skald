//! Wie dick eine Figur um jeden Knochen ist, gemessen an ihrem Netz. Daraus werden die Körper zum Umfallen.
use super::{Cooker, stamp};
use crate::{anim::Rig, files};
use anyhow::{Context, Result};
use glam::Vec3;
use skald_asset::Model;
use std::{collections::BTreeMap, path::PathBuf};

/// Erhöhen, wenn sich das Messen ändert
const GIRTH_VERSION: u32 = 1;

fn measure(m: &Model) -> BTreeMap<String, f32> {
    let bones = &m.info.bones;
    let mut at: Vec<Vec3> = vec![];
    for b in bones {
        at.push(if b.parent < 0 { b.pos } else { at[b.parent as usize] + b.pos });
    }
    // Ohne Kind zeigt nichts, wohin der Knochen läuft: Dann zählt der Abstand von der Achse nach oben
    let axis = |b: usize| {
        let kids = (0..bones.len()).filter(|c| bones[*c].parent == b as i32).map(|c| at[c] - at[b]);
        kids.max_by(|a, b| a.length().total_cmp(&b.length())).and_then(|d| d.try_normalize()).unwrap_or(Vec3::Y)
    };
    let axes: Vec<Vec3> = (0..bones.len()).map(axis).collect();
    let mut far: Vec<Vec<f32>> = vec![vec![]; bones.len()];
    for (v, s) in m.figure.vertices.iter().zip(&m.figure.skin) {
        let k = (0..4).max_by_key(|k| s.weights[*k]).unwrap_or(0);
        let b = s.joints[k] as usize;
        if s.weights[k] > 150 && b < bones.len() {
            let d = Vec3::from(v.pos) - at[b];
            far[b].push((d - axes[b] * d.dot(axes[b])).length());
        }
    }
    let mid = |v: &mut Vec<f32>| {
        v.sort_by(f32::total_cmp);
        v[v.len() * 6 / 10]
    };
    let named = bones.iter().zip(&mut far).filter(|(_, v)| v.len() > 30);
    named.map(|(b, v)| (b.name.clone(), mid(v))).collect()
}

impl Cooker {
    pub(super) fn beside(&self, name: &str, ext: &str) -> PathBuf {
        self.mesh_files(name).1.with_extension(ext)
    }
    /// Dicke je Knochenname
    pub fn girth(&self, name: &str) -> Result<BTreeMap<String, f32>> {
        let out = self.beside(name, "girth");
        let read = || Ok(serde_json::from_str(&files::read_to_string(&out)?)?);
        let Some(st) = stamp(&self.mesh_files(name).0) else {
            return if files::exists(&out) { read() } else { Ok(measure(&self.mesh(name)?)) };
        };
        // Eigene Zeile in der Datei statt `.key`, den gibt es für das Modell schon
        let key = format!("{GIRTH_VERSION}-{st}");
        let mark = out.with_extension("girth.key");
        if out.exists() && std::fs::read_to_string(&mark).is_ok_and(|k| k == key) {
            return read();
        }
        let g = measure(&self.mesh(name)?);
        self.replace(&out, serde_json::to_string(&g)?.as_bytes())?;
        self.replace(&mark, key.as_bytes())?;
        Ok(g)
    }
}

impl crate::assets::Assets {
    pub fn girth(&self, model: &str, rig: &Rig) -> Result<BTreeMap<usize, f32>> {
        if !self.cook.has_mesh(model) {
            return Ok(BTreeMap::new());
        }
        let g = self.cook.girth(model).with_context(|| format!("model '{model}'"))?;
        Ok(g.into_iter().filter_map(|(n, r)| Some((rig.bone(&n)?, r))).collect())
    }
}
