//! Haut: Knochen als Knoten in ihrer Grundhaltung und die Gewichte der Punkte.
use super::{
    Prim,
    nodes::{Build, Thing},
    place::{matrix, parts},
};
use glam::DMat4;
use serde_json::{Value, json};
use std::{collections::HashMap, rc::Rc};

/// Gewichte je Punkt, in Gruppen zu vier
const MOST: usize = 8;

/// Ein Skelett in der Ausgabe
pub struct Bones {
    /// Ganze Namen, `Hips/Spine`
    pub names: Vec<String>,
    pub nodes: Vec<usize>,
    /// Lage zum Elternknochen: Ort, Drehung, Größe
    pub rest: Vec<([f32; 3], [f32; 4], [f32; 3])>,
    /// Lage im Skelett, als die Haut daran kam
    bind: Vec<DMat4>,
}
/// Woran ein Netz hängt
pub struct Hold {
    /// Pfad des Skeletts
    pub path: String,
    bones: Rc<Bones>,
    /// Lage des Netzes, als es an die Knochen kam
    geometry: DMat4,
    /// Knochen des Netzes → Knochen des Skeletts
    map: Vec<u32>,
    ids: Vec<usize>,
    weights: Vec<f64>,
    /// So viele Gewichte je Punkt
    each: usize,
    /// Ein Satz gilt für alle Punkte
    one: bool,
}
impl Hold {
    /// Knochen und Gewichte eines Punkts, das größte zuerst, zusammen 1
    fn at(&self, point: usize) -> [(u32, f32); MOST] {
        let from = if self.one { 0 } else { point.saturating_mul(self.each) };
        let to = from.saturating_add(self.each);
        let own = self.ids.get(from..to).unwrap_or_default().iter().zip(self.weights.get(from..to).unwrap_or_default());
        let own = own.filter(|(_, w)| **w > 0.0 && w.is_finite());
        let mut all: Vec<(u32, f64)> = own.filter_map(|(i, w)| Some((*self.map.get(*i)?, *w))).collect();
        all.sort_by(|a, b| b.1.total_cmp(&a.1));
        all.truncate(MOST);
        let sum: f64 = all.iter().map(|w| w.1).sum();
        // Ein Punkt ohne Gewicht geht mit dem ersten Knochen, statt stehen zu bleiben
        let mut out = [(0, 0.0); MOST];
        out[0].1 = 1.0;
        out.iter_mut().zip(&all).for_each(|(o, w)| *o = (w.0, (w.1 / sum) as f32));
        out
    }
}
impl<'a> Build<'a> {
    /// Die Knochen eines Skeletts. Ihre Knoten entstehen beim ersten Mal
    pub fn bones(&mut self, path: &str) -> Option<Rc<Bones>> {
        if let Some(b) = self.bones.get(path) {
            return b.clone();
        }
        let b = self.grow_bones(path).map(Rc::new);
        self.bones.insert(path.into(), b.clone());
        b
    }
    fn grow_bones(&mut self, path: &str) -> Option<Bones> {
        let (p, top) = (*self.all.get(path)?, *self.nodes.get(path)?);
        let names = p.value("joints").map(|v| v.texts.clone()).filter(|n| !n.is_empty())?;
        let all = |n: &str| -> Option<Vec<DMat4>> {
            let v = p.value(n).filter(|v| v.nums.len() == names.len() * 16)?;
            v.nums.chunks_exact(16).map(matrix).collect()
        };
        let ups = parents(&names);
        let (bind, local) = match (all("bindTransforms"), all("restTransforms")) {
            (Some(bind), _) => {
                let local = |k: usize| ups[k].map_or(bind[k], |u| bind[u].inverse() * bind[k]);
                let local: Vec<DMat4> = (0..names.len()).map(local).collect();
                (bind, local)
            }
            (None, Some(rest)) => {
                let mut bind: Vec<DMat4> = vec![];
                for (k, r) in rest.iter().enumerate() {
                    let up = ups[k].map_or(DMat4::IDENTITY, |u| bind[u]);
                    bind.push(up * *r);
                }
                (bind, rest)
            }
            _ => {
                self.out.lose("These skeletons have no pose and are left out", path);
                return None;
            }
        };
        let short = |n: &String| n.rsplit('/').next().unwrap_or_default().to_string();
        let nodes: Vec<usize> = names.iter().zip(&local).map(|(n, l)| self.out.node(&short(n), l.as_mat4())).collect();
        for (k, u) in ups.iter().enumerate() {
            self.out.hang(nodes[k], u.map_or(top, |u| nodes[u]));
        }
        Some(Bones { names, nodes, rest: local.iter().map(parts).collect(), bind })
    }
    /// Pfad des Skeletts, an dem etwas hängt: genannt, oder das einzige in derselben Figur
    fn skeleton(&self, path: &str) -> Option<String> {
        if let Some(l) = self.above(path).find_map(|(_, p)| p.link("skel:skeleton")) {
            return Some(l.into());
        }
        let (root, _) = self.above(path).find(|(_, p)| p.kind == "SkelRoot")?;
        let below = |k: &&String| k.strip_prefix(root).is_some_and(|r| r.starts_with('/'));
        self.all.iter().filter(|(_, p)| p.kind == "Skeleton").map(|(k, _)| k).filter(below).min().cloned()
    }
    pub fn hold(&mut self, t: &Thing<'a>) -> Option<Hold> {
        let p: &'a Prim = t.prim;
        let (ids, weights) = (p.props.get("primvars:skel:jointIndices")?, p.value("primvars:skel:jointWeights")?);
        let path = self.skeleton(&t.path)?;
        let bones = self.bones(&path)?;
        let own = self.above(&t.path).find_map(|(_, p)| p.value("skel:joints")).filter(|v| !v.texts.is_empty());
        let map: Vec<u32> = match own {
            Some(v) => {
                let find = |n: &String| bones.names.iter().position(|b| b == n).unwrap_or(0) as u32;
                v.texts.iter().map(find).collect()
            }
            None => (0..bones.names.len() as u32).collect(),
        };
        let ids_all = ids.now()?.ids();
        let one = ids.spread == "constant";
        let points = p.value("points").map_or(0, |v| v.nums.len() / 3);
        // Ohne Angabe sagt die Menge, wie viele es je Punkt sind
        let each = if one { ids_all.len() } else { ids.each.max(ids_all.len() / points.max(1)) };
        let geometry = p.value("primvars:skel:geomBindTransform").and_then(|v| matrix(&v.nums));
        let geometry = geometry.unwrap_or(DMat4::IDENTITY);
        Some(Hold { path, bones, geometry, map, ids: ids_all, weights: weights.nums.clone(), each, one })
    }
    pub fn skin(&mut self, h: &Hold) -> usize {
        let one = |b: &DMat4| {
            let m = b.inverse() * h.geometry;
            let m = if m.is_finite() { m } else { DMat4::IDENTITY };
            m.as_mat4().to_cols_array()
        };
        let bind: Vec<f32> = h.bones.bind.iter().flat_map(one).collect();
        let bind = self.out.doc.add_floats(16, &bind);
        self.out.doc.add("skins", json!({"joints": h.bones.nodes, "inverseBindMatrices": bind}))
    }
    /// Gewichte zu den Ecken eines Teils, `points` sind ihre Punkte
    pub fn weights(&mut self, h: &Hold, points: impl Iterator<Item = usize>, to: &mut Value) {
        let all: Vec<[(u32, f32); MOST]> = points.map(|p| h.at(p)).collect();
        let sets = if all.iter().any(|w| w[4].1 > 0.0) { 2 } else { 1 };
        for set in 0..sets {
            let own = || all.iter().flat_map(move |w| &w[set * 4..set * 4 + 4]);
            let joints: Vec<u32> = own().map(|w| w.0).collect();
            let weights: Vec<f32> = own().map(|w| w.1).collect();
            to[format!("JOINTS_{set}")] = self.out.doc.add_numbers(4, &joints).into();
            to[format!("WEIGHTS_{set}")] = self.out.doc.add_floats(4, &weights).into();
        }
    }
}
/// Wer über wem steht, nach den ganzen Namen. Eltern kommen vor ihren Kindern. Wo nicht, fängt eine neue Wurzel an
fn parents(names: &[String]) -> Vec<Option<usize>> {
    let place: HashMap<&str, usize> = names.iter().enumerate().map(|(k, n)| (n.as_str(), k)).collect();
    let up = |k: usize| {
        let mut n = names[k].as_str();
        while let Some((rest, _)) = n.rsplit_once('/') {
            if let Some(i) = place.get(rest).filter(|i| **i < k) {
                return Some(*i);
            }
            n = rest;
        }
        None
    };
    (0..names.len()).map(up).collect()
}
