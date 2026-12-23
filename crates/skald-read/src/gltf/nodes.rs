//! Die Knoten der Szene: Reihenfolge, Eltern und Lage in der Welt.
use super::{Doc, floats, index, limits::DEEP};
use glam::{Mat4, Quat, Vec3};
use serde_json::Value;
use std::collections::HashSet;

/// Knoten der Szene, Eltern stehen vor Kindern
pub struct Node {
    pub index: usize,
    pub name: String,
    /// Stelle in derselben Liste
    pub parent: Option<usize>,
    pub global: Mat4,
    pub mesh: Option<usize>,
    pub skin: Option<usize>,
    /// Er oder etwas über ihm ist ausgeblendet
    pub hidden: bool,
}

/// Punkt oder Richtung einer Knotenlage
pub fn place(m: &Mat4) -> Vec3 {
    m.w_axis.truncate()
}

fn list(v: &Value) -> Vec<usize> {
    v.as_array().map_or(vec![], |a| a.iter().filter_map(index).collect())
}

/// Lage zum Elternknoten: als Matrix oder als Verschiebung, Drehung und Größe
pub fn local(n: &Value) -> Mat4 {
    if n["matrix"].is_array() {
        return Mat4::from_cols_array(&floats(&n["matrix"], Mat4::IDENTITY.to_cols_array()));
    }
    let r = Quat::from_array(floats(&n["rotation"], [0.0, 0.0, 0.0, 1.0]));
    Mat4::from_scale_rotation_translation(
        floats(&n["scale"], [1.0; 3]).into(),
        if r.length() > 1e-6 { r.normalize() } else { Quat::IDENTITY },
        floats::<3>(&n["translation"], [0.0; 3]).into(),
    )
}

impl Doc {
    /// Wurzeln der Startszene. Ohne Szene alle Knoten, die niemandes Kind sind.
    pub(crate) fn roots(&self) -> Vec<usize> {
        let all = self.list("nodes");
        let scene = &self.j["scenes"][self.scene()];
        if scene.is_null() {
            let c: HashSet<usize> = all.iter().flat_map(|n| list(&n["children"])).collect();
            (0..all.len()).filter(|i| !c.contains(i)).collect()
        } else {
            list(&scene["nodes"])
        }
    }
    /// Kinder eines Knotens, die es gibt
    pub(crate) fn children(&self, node: usize) -> Vec<usize> {
        let all = self.list("nodes");
        let mut c = all.get(node).map_or(vec![], |n| list(&n["children"]));
        c.retain(|c| *c < all.len());
        c
    }
    /// Alle Knoten der Szene mit ihrer Lage in der Welt
    pub fn nodes(&self) -> Vec<Node> {
        let all = self.list("nodes");
        let (mut seen, mut hidden) = (vec![false; all.len()], vec![false; all.len()]);
        let mut todo: Vec<(usize, Option<usize>)> = self.roots().iter().rev().map(|r| (*r, None)).collect();
        let (mut out, mut deep): (Vec<Node>, Vec<usize>) = (vec![], vec![]);
        while let Some((i, parent)) = todo.pop() {
            // Kreise und doppelte Eltern sind verboten, sollen aber nicht hängen bleiben
            let own = parent.map_or(1, |p| deep[p] + 1);
            if seen.get(i).copied().unwrap_or(true) || own > DEEP {
                continue;
            }
            seen[i] = true;
            let dark = all[i]["extensions"]["KHR_node_visibility"]["visible"].as_bool() == Some(false);
            hidden[i] = dark || parent.is_some_and(|p| hidden[out[p].index]);
            let n = &all[i];
            let global = parent.map_or(Mat4::IDENTITY, |p: usize| out[p].global) * local(n);
            todo.extend(list(&n["children"]).iter().rev().map(|c| (*c, Some(out.len()))));
            deep.push(own);
            out.push(Node {
                index: i,
                name: n["name"].as_str().unwrap_or("").into(),
                parent,
                global,
                mesh: index(&n["mesh"]).filter(|_| !hidden[i]),
                skin: index(&n["skin"]),
                hidden: hidden[i],
            });
        }
        out
    }
}
