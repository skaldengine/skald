//! Netze: Vielecke in Dreiecke zerlegen, nach Material teilen und gleiche Ecken zusammenlegen.
use super::{Build, name, three};
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use ufbx::{List, Mesh, Node};

/// Mehr UV-Sätze nimmt der Import nicht mit
const SETS: usize = 4;
/// Ecken aller Netze zusammen. Dasselbe Netz kann mit immer neuen Materialien dastehen und zählt dann jedes Mal
const MOST: usize = 150_000_000;
/// Eine Ecke: Punkt, Normale, UV, Farbe. Gleich ist, was in allen Bits gleich ist
type Key = [u32; 4 + 2 * SETS + 4];

/// Nummern in der Ausgabe
#[derive(Clone, Copy)]
pub struct Made {
    pub mesh: usize,
    pub skin: Option<usize>,
}

/// Wert einer Ecke. `None` nur bei kaputten Dateien
fn at<T: Copy>(values: &List<T>, places: &List<u32>, corner: u32) -> Option<T> {
    values.get(*places.get(corner as usize)? as usize).copied()
}
fn bits(x: f64) -> u32 {
    let x = x as f32;
    // −0 und 0 sind dieselbe Ecke, und Unzahlen sollen nicht bis ins Spiel kommen
    if x.is_finite() && x != 0.0 { x.to_bits() } else { 0 }
}
fn key(m: &Mesh, c: u32) -> Key {
    let mut k = [0; 4 + 2 * SETS + 4];
    k[0] = m.vertex_indices.get(c as usize).copied().unwrap_or(0);
    if let Some(n) = at(&m.vertex_normal.values, &m.vertex_normal.indices, c) {
        k[1..4].copy_from_slice(&[n.x, n.y, n.z].map(bits));
    }
    for (s, u) in m.uv_sets.iter().take(SETS).enumerate() {
        if let Some(u) = at(&u.vertex_uv.values, &u.vertex_uv.indices, c) {
            // Hier zählt v von unten, in glTF von oben
            k[4 + 2 * s..6 + 2 * s].copy_from_slice(&[u.x, 1.0 - u.y].map(bits));
        }
    }
    if let Some(q) = at(&m.vertex_color.values, &m.vertex_color.indices, c) {
        k[4 + 2 * SETS..].copy_from_slice(&[q.x, q.y, q.z, q.w].map(bits));
    }
    k
}
/// Ecken aller Dreiecke, nach Material getrennt
fn triangles(m: &Mesh) -> BTreeMap<u32, Vec<u32>> {
    let mut parts: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    let mut three = vec![];
    for (i, face) in m.faces.iter().enumerate() {
        if face.num_indices < 3 || m.face_hole.get(i).copied().unwrap_or(false) {
            continue;
        }
        three.resize((face.num_indices as usize - 2) * 3, 0);
        let n = ufbx::triangulate_face(&mut three, m, *face) as usize * 3;
        parts.entry(m.face_material.get(i).copied().unwrap_or(0)).or_default().extend(&three[..n]);
    }
    parts
}

impl<'a> Build<'a> {
    /// Ein Netz an einem Knoten. Steht es öfter mit denselben Materialien da, entsteht es nur einmal
    pub fn mesh(&mut self, node: &'a Node, m: &'a Mesh) -> Result<Option<Made>> {
        let looks = if node.materials.count > 0 { &node.materials } else { &m.materials };
        let looks: Vec<u32> = looks.iter().map(|x| x.element.typed_id).collect();
        let which = (m.element.typed_id, looks);
        if let Some(made) = self.done.get(&which) {
            return Ok(*made);
        }
        self.corners += m.num_indices;
        ensure!(self.corners <= MOST, "its meshes have more than {MOST} corners. Split the file");
        let skin = self.skin(m);
        let shapes = self.shapes(m);
        let mut parts = vec![];
        for (slot, corners) in triangles(m) {
            let (mut seen, mut keys) = (HashMap::<Key, u32>::new(), Vec::<Key>::new());
            let corner = |c: &u32| {
                let k = key(m, *c);
                *seen.entry(k).or_insert_with(|| {
                    keys.push(k);
                    keys.len() as u32 - 1
                })
            };
            let idx: Vec<u32> = corners.iter().map(corner).collect();
            let mut p = json!({"attributes": self.fields(m, &keys), "indices": self.doc.add_numbers(1, &idx)});
            if skin.is_some() {
                self.weights(m, &keys, &mut p["attributes"]);
            }
            if !shapes.is_empty() {
                p["targets"] = shapes.iter().map(|s| self.target(s, &keys)).collect::<Vec<Value>>().into();
            }
            if let Some(l) = which.1.get(slot as usize) {
                p["material"] = self.look_of(*l, m).into();
            }
            parts.push(p);
        }
        let made = if parts.is_empty() {
            None
        } else {
            let names: Vec<&str> = shapes.iter().map(|s| s.name.as_str()).collect();
            let j = json!({"name": name(&m.element), "primitives": parts, "extras": {"targetNames": names}});
            Some(Made { mesh: self.doc.add("meshes", j), skin })
        };
        self.done.insert(which, made);
        Ok(made)
    }
    /// Zahlenfelder der Ecken
    fn fields(&mut self, m: &Mesh, keys: &[Key]) -> Value {
        let point =
            |k: &Key| m.vertices.get(k[0] as usize).map_or([0.0; 3], three).map(|x| f32::from_bits(bits(x as f64)));
        let part = |from: usize, n: usize| -> Vec<f32> {
            keys.iter().flat_map(|k| k[from..from + n].iter().map(|b| f32::from_bits(*b))).collect()
        };
        let pos: Vec<f32> = keys.iter().flat_map(point).collect();
        let mut a = json!({"POSITION": self.doc.add_floats(3, &pos)});
        if m.vertex_normal.exists {
            a["NORMAL"] = self.doc.add_floats(3, &part(1, 3)).into();
        }
        for s in 0..m.uv_sets.len().min(SETS) {
            a[format!("TEXCOORD_{s}")] = self.doc.add_floats(2, &part(4 + 2 * s, 2)).into();
        }
        if m.vertex_color.exists {
            let raw = part(4 + 2 * SETS, 4);
            // Masken bleiben, wie sie sind, Farben stehen so da, wie der Bildschirm sie zeigt
            a["_COLOR_STORED"] = self.doc.add_floats(4, &raw).into();
            let seen: Vec<f32> =
                raw.iter().enumerate().map(|(i, x)| if i % 4 == 3 { *x } else { linear(*x) }).collect();
            a["COLOR_0"] = self.doc.add_floats(4, &seen).into();
        }
        a
    }
    /// Nummer des Materials in der Ausgabe
    fn look_of(&mut self, id: u32, m: &Mesh) -> usize {
        if let Some(i) = self.looks.iter().position(|l| l.0 == id) {
            return i;
        }
        self.looks.push((id, m.uv_sets.iter().map(|s| s.name.to_string()).collect()));
        self.looks.len() - 1
    }
}
fn linear(x: f32) -> f32 {
    if x <= 0.04045 { x.max(0.0) / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }
}
