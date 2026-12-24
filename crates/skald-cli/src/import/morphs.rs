//! Formziele eines Netzteils (glTF `targets`): Verschiebung und Normale je Ecke in Skald-Lage.
use super::{fields::Fields, part::Shape};
use anyhow::{Context, Result, ensure};
use glam::{Mat3, Mat4, Vec3};
use serde_json::Value;
use skald_asset::{RawMorph, STILL};
use skald_read::gltf::{Doc, index};
use std::collections::HashMap;

/// Bewegung unter dieser Länge in Metern zählt nicht
const STILLNESS: f32 = 1e-6;

/// Wird nach den Ecken angehängt. `source`: Ecke der Datei je neuer Ecke, `idx`: Dreiecke mit Ecken der Datei
pub struct Part<'a> {
    pub doc: &'a Doc,
    pub mesh: &'a Value,
    pub part: &'a Value,
    pub place: &'a [Mat4],
    pub source: &'a [u32],
    pub idx: &'a [u32],
}

/// Skald verformt nur, was ein Skelett hat. Einem Modell ohne gibt `Skeleton::puppet` eins
pub fn add(p: &Part, f: &Fields, out: &mut Shape) -> Result<()> {
    let m = &mut out.mesh;
    let Some(targets) = p.part["targets"].as_array().filter(|t| !t.is_empty()) else {
        if !m.morphs.targets.is_empty() {
            m.morphs.of.resize(m.vertices.len(), STILL);
        }
        return Ok(());
    };
    if m.skin.is_empty() {
        out.notes.insert("Morph targets are left out with --static and --split, the base shape is used".into());
        return Ok(());
    }
    let first = m.morphs.of.iter().filter(|s| **s != STILL).max().map_or(0, |s| s + 1);
    m.morphs.of.resize(m.vertices.len() - p.source.len(), STILL);
    m.morphs.of.extend(p.source.iter().map(|s| s + first));
    for (k, t) in targets.iter().enumerate() {
        let name = name(p.mesh, k);
        let (pos, normal) = moves(p, f, t).with_context(|| format!("morph target '{name}'"))?;
        let i = m.morphs.targets.iter().position(|t| t.name == name).unwrap_or_else(|| {
            m.morphs.targets.push(RawMorph { name, ..Default::default() });
            m.morphs.targets.len() - 1
        });
        let out = &mut m.morphs.targets[i];
        for (v, (p, n)) in pos.into_iter().zip(normal).enumerate() {
            if p.length() > STILLNESS || n.length() > 1e-3 {
                out.slots.push(first + v as u32);
                out.pos.push(p.into());
                out.normal.push(n.into());
            }
        }
    }
    Ok(())
}

/// Name eines Formziels, in Skald derselbe wie in der Datei
pub fn name(mesh: &Value, k: usize) -> String {
    mesh["extras"]["targetNames"][k].as_str().map_or_else(|| format!("morph{k}"), String::from)
}

/// Verschiebung und Änderung der Normale aller Ecken der Datei
fn moves(p: &Part, f: &Fields, t: &Value) -> Result<(Vec<Vec3>, Vec<Vec3>)> {
    let read = |k: &str| -> Result<Option<Vec<Vec3>>> {
        let Some(a) = index(&t[k]) else { return Ok(None) };
        let v = p.doc.vecs::<3>(a)?;
        ensure!(v.len() == f.n, "it has {} vertices instead of {}", v.len(), f.n);
        ensure!(v.iter().flatten().all(|x| x.is_finite()), "it contains invalid numbers (NaN)");
        Ok(Some(v.into_iter().enumerate().map(|(i, v)| Mat3::from_mat4(p.place[i]) * Vec3::from(v)).collect()))
    };
    let pos = read("POSITION")?.unwrap_or_else(|| vec![Vec3::ZERO; f.n]);
    if let Some(n) = read("NORMAL")? {
        // Die Größe der Szene darf die Normale nicht verändern
        let scale = p.place.first().map_or(1.0, |m| m.determinant().abs().cbrt());
        return Ok((pos, n.into_iter().map(|n| n / scale.max(1e-6)).collect()));
    }
    let rest: Vec<Vec3> = (0..f.n).map(|i| p.place[i].transform_point3(f.pos[i].into())).collect();
    let moved: Vec<Vec3> = rest.iter().zip(&pos).map(|(a, b)| *a + *b).collect();
    let (a, b) = (smooth(&rest, &rest, p.idx), smooth(&rest, &moved, p.idx));
    Ok((pos, a.iter().zip(&b).map(|(a, b)| *b - *a).collect()))
}

/// Weiche Normalen. Ecken, die in Ruhe am selben Ort liegen, zählen als eine.
fn smooth(rest: &[Vec3], now: &[Vec3], idx: &[u32]) -> Vec<Vec3> {
    let key = |i: usize| rest[i].to_array().map(|x| (x * 1e5).round() as i32);
    let mut sum: HashMap<[i32; 3], Vec3> = HashMap::new();
    for t in idx.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|k| now[t[k] as usize]);
        let n = (b - a).cross(c - a);
        t.iter().for_each(|i| *sum.entry(key(*i as usize)).or_default() += n);
    }
    (0..rest.len()).map(|i| sum.get(&key(i)).copied().unwrap_or_default().normalize_or_zero()).collect()
}
