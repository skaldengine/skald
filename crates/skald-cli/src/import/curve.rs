//! Kurven aus glTF: wie sich Knoten mit der Zeit bewegen, und daraus die Lage jedes Knotens zu jeder Zeit.
use anyhow::{Context, Result, ensure};
use glam::{Mat4, Quat, Vec3, Vec4};
use serde_json::Value;
use skald_read::gltf::{Doc, Node, floats, index, local};
use std::collections::{BTreeSet, HashMap};

/// Eine Eigenschaft eines Knotens
pub struct Curve {
    /// Knoten in der Zählung der Datei
    pub node: usize,
    path: String,
    kind: String,
    times: Vec<f32>,
    width: usize,
    v: Vec<f32>,
}
impl Curve {
    fn value(&self, i: usize, part: usize) -> Vec4 {
        let per = if self.kind == "CUBICSPLINE" { 3 } else { 1 };
        let a = (i * per + part) * self.width;
        let mut o = Vec4::ZERO;
        (0..self.width).for_each(|k| o[k] = self.v[a + k]);
        o
    }
    fn at(&self, t: f32) -> Vec4 {
        let mid = (self.kind == "CUBICSPLINE") as usize;
        let n = self.times.len();
        let i = self.times.partition_point(|x| *x <= t);
        if i == 0 || i == n || self.kind == "STEP" {
            return self.value(i.saturating_sub(1).min(n - 1), mid);
        }
        let (a, b) = (self.times[i - 1], self.times[i]);
        let (d, u) = (b - a, (t - a) / (b - a).max(1e-6));
        let (p, mut q) = (self.value(i - 1, mid), self.value(i, mid));
        if mid == 1 {
            let (u2, u3) = (u * u, u * u * u);
            return p * (2.0 * u3 - 3.0 * u2 + 1.0)
                + self.value(i - 1, 2) * d * (u3 - 2.0 * u2 + u)
                + q * (3.0 * u2 - 2.0 * u3)
                + self.value(i, 0) * d * (u3 - u2);
        }
        if self.path == "rotation" {
            q = if p.dot(q) < 0.0 { -q } else { q };
            return turn(p).slerp(turn(q), u).into();
        }
        p.lerp(q, u)
    }
    /// Bleibt der Knoten dabei, wie er in der Datei steht? Viele Programme schreiben auch für alles Stille eine Kurve
    pub fn still(&self, node: &Value) -> bool {
        let (scale, rest, pos) = parts(node);
        let mid = (self.kind == "CUBICSPLINE") as usize;
        (0..self.times.len()).map(|i| self.value(i, mid)).all(|v| match self.path.as_str() {
            "rotation" => turn(v).dot(rest).abs() > 1.0 - 1e-6,
            path => {
                let or = if path == "scale" { scale } else { pos };
                (v.truncate() - or).abs().max_element() <= 1e-5 * or.abs().max_element().max(1.0)
            }
        })
    }
}
fn turn(v: Vec4) -> Quat {
    Quat::from_vec4(v.normalize_or(Vec4::W))
}
/// Größe, Drehung und Ort eines Knotens
fn parts(node: &Value) -> (Vec3, Quat, Vec3) {
    let r = floats(&node["rotation"], [0.0, 0.0, 0.0, 1.0]);
    (floats(&node["scale"], [1.0; 3]).into(), turn(r.into()), floats(&node["translation"], [0.0; 3]).into())
}
/// Namen aller Animationen. Ohne Namen heißen sie nach ihrer Nummer
pub fn names(d: &Doc) -> Vec<String> {
    let name = |(i, a): (usize, &Value)| a["name"].as_str().map_or(format!("motion_{i}"), str::to_string);
    d.list("animations").iter().enumerate().map(name).collect()
}
/// Kurven einer Animation, die etwas an seinen Platz bringen. Andere, etwa für Formziele, fehlen
pub fn curves(d: &Doc, clip: usize) -> Result<Vec<Curve>> {
    let a = d.list("animations").get(clip).context("the animation is missing in the file")?;
    let mut curves = vec![];
    for c in a["channels"].as_array().context("an animation has no channels")? {
        let (path, node) = (c["target"]["path"].as_str().unwrap_or(""), index(&c["target"]["node"]));
        let Some(node) = node.filter(|_| ["translation", "rotation", "scale"].contains(&path)) else { continue };
        let s = &a["samplers"][index(&c["sampler"]).context("a channel has no sampler")?];
        let (_, times) = d.read(index(&s["input"]).context("a sampler has no input")?)?;
        let (width, v) = d.read(index(&s["output"]).context("a sampler has no output")?)?;
        let kind = s["interpolation"].as_str().unwrap_or("LINEAR").to_string();
        let per = if kind == "CUBICSPLINE" { 3 } else { 1 };
        ensure!(!times.is_empty() && v.len() >= times.len() * width * per && width <= 4, "a curve is damaged");
        let (times, v) = (times.iter().map(|x| *x as f32), v.iter().map(|x| *x as f32));
        curves.push(Curve { node, path: path.into(), kind, times: times.collect(), width, v: v.collect() });
    }
    ensure!(curves.iter().all(|c| c.times.is_sorted()), "the times of a curve run backwards");
    Ok(curves)
}

/// Alle Knoten zu jeder Zeit einer Animation
pub struct Poses {
    /// Was sich bewegt oder an etwas hängt, das sich bewegt. Eltern stehen vor Kindern
    moving: Vec<Moving>,
    pub first: f32,
    pub last: f32,
    /// Sekunden zwischen zwei Bildern der Aufnahme
    pub frame: f32,
}
struct Moving {
    /// Stelle in den Knoten der Szene
    at: usize,
    parent: Option<usize>,
    /// Was über einem Knoten ohne Eltern liegt
    top: Mat4,
    own: Own,
}
/// Lage zum Elternknoten
enum Own {
    Still(Mat4),
    /// Größe, Drehung und Ort ohne Animation, dazu, was sich davon ändert
    Moved([Vec4; 3], Vec<Curve>),
}
/// Lage aller Knoten in der Datei. Damit fängt `Poses::at` an
pub fn rest(nodes: &[Node]) -> Vec<Mat4> {
    nodes.iter().map(|n| n.global).collect()
}
impl Poses {
    pub fn new(d: &Doc, nodes: &[Node], curves: Vec<Curve>) -> Self {
        let first = curves.iter().map(|c| c.times[0]).fold(f32::MAX, f32::min);
        let last = curves.iter().map(|c| c.times[c.times.len() - 1]).fold(first, f32::max);
        let most = curves.iter().map(|c| c.times.len()).max().unwrap_or(1);
        let frame = (last - first) / (most - 1).max(1) as f32;
        let mut by: HashMap<usize, Vec<Curve>> = HashMap::new();
        curves.into_iter().for_each(|c| by.entry(c.node).or_default().push(c));
        let mut moving = vec![];
        let mut known = BTreeSet::new();
        for (k, n) in nodes.iter().enumerate() {
            let own = by.remove(&n.index);
            if own.is_none() && n.parent.is_none_or(|p| !known.contains(&p)) {
                continue;
            }
            let j = &d.list("nodes")[n.index];
            // Eine liegende Datei ist schon aufgerichtet, das steckt nur in der Lage in der Welt
            let top = n.global * local(j).inverse();
            let top = if n.parent.is_none() && top.is_finite() { top } else { Mat4::IDENTITY };
            let (s, r, p) = parts(j);
            let own = own.map_or(Own::Still(local(j)), |c| Own::Moved([s.extend(0.0), r.into(), p.extend(0.0)], c));
            known.insert(k);
            moving.push(Moving { at: k, parent: n.parent, top, own });
        }
        Self { moving, first, last, frame }
    }
    /// Welche Knoten dabei nicht stehen bleiben
    pub fn moving(&self) -> impl Iterator<Item = usize> + '_ {
        self.moving.iter().map(|m| m.at)
    }
    /// Alles, was sich bewegt, an seinen Platz zur Zeit `t` bringen
    pub fn at(&self, t: f32, g: &mut [Mat4]) {
        for m in &self.moving {
            let up = m.parent.map_or(m.top, |p| g[p]);
            g[m.at] = up
                * match &m.own {
                    Own::Still(m) => *m,
                    Own::Moved(rest, curves) => {
                        let mut v = *rest;
                        for c in curves {
                            let k = ["scale", "rotation"].iter().position(|p| *p == c.path).unwrap_or(2);
                            v[k] = c.at(t);
                        }
                        Mat4::from_scale_rotation_translation(v[0].truncate(), turn(v[1]), v[2].truncate())
                    }
                };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::{size, tests::Glb};
    use serde_json::json;
    /// Ein Rad an einem Wagen: Der Wagen fährt, das Rad dreht sich, daneben steht ein Pfosten mit einer Kurve ohne Weg
    fn cart() -> Doc {
        let mut g = Glb::default();
        let t = g.floats("SCALAR", 1, &[0.0, 1.0]);
        let go = g.floats("VEC3", 3, &[0.0, 0.0, 0.0, 4.0, 0.0, 0.0]);
        let roll = g.floats("VEC4", 4, &[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0]);
        let stay = g.floats("VEC3", 3, &[7.0, 0.0, 0.0, 7.0, 0.0, 0.0]);
        let to = |s: usize, n: usize, path: &str| json!({"sampler": s, "target": {"node": n, "path": path}});
        let b = g.build(json!({"nodes": [
            {"name": "Cart", "children": [1]}, {"name": "Wheel", "translation": [0, 1, 0]},
            {"name": "Post", "translation": [7, 0, 0]}],
            "animations": [{"channels": [to(0, 0, "translation"), to(1, 1, "rotation"), to(2, 2, "translation")],
                "samplers": [{"input": t, "output": go}, {"input": t, "output": roll}, {"input": t, "output": stay}]}]}));
        Doc::parse(&b, std::path::Path::new(".")).unwrap()
    }
    #[test]
    fn children_go_along() {
        let d = cart();
        let c = curves(&d, 0).unwrap();
        let still: Vec<bool> = c.iter().map(|c| c.still(&d.list("nodes")[c.node])).collect();
        assert_eq!((still, names(&d)), (vec![false, false, true], vec!["motion_0".to_string()]));
        for up in [false, true] {
            let mut nodes = d.nodes();
            if up {
                size::upright(&mut nodes, 1.0);
            }
            let p = Poses::new(&d, &nodes, curves(&d, 0).unwrap());
            assert_eq!((p.first, p.last), (0.0, 1.0));
            let mut g = rest(&nodes);
            p.at(0.5, &mut g);
            let to = |v: Vec3| if up { Vec3::new(v.x, v.z, -v.y) } else { v };
            assert!(g[1].w_axis.truncate().distance(to(Vec3::new(2.0, 1.0, 0.0))) < 1e-4);
            assert!(g[1].transform_vector3(Vec3::X).distance(to(Vec3::Y)) < 1e-3);
            assert!(g[2].w_axis.truncate().distance(to(Vec3::X * 7.0)) < 1e-4);
        }
    }
}
