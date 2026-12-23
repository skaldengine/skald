//! Animationen aus glTF: Kurven je Knoten, daraus die Lage aller Knoten in festem Takt.
use super::{
    super::{limbs::slots, vrm},
    source::{Place, Source},
};
use anyhow::{Context, Result, ensure};
use glam::{Mat4, Quat, Vec3, Vec4};
use skald_read::gltf::{Doc, Node, floats, index};
use std::collections::HashMap;

struct Curve {
    node: usize,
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
            return Quat::from_vec4(p.normalize()).slerp(Quat::from_vec4(q.normalize()), u).into();
        }
        p.lerp(q, u)
    }
}
/// Längste Aufnahme in Sekunden
const LONGEST: f32 = 3600.0;

/// Namen aller Animationen. Ohne Namen heißen sie nach ihrer Nummer
pub fn names(d: &Doc) -> Vec<String> {
    let name = |(i, a): (usize, &serde_json::Value)| a["name"].as_str().map_or(format!("motion_{i}"), str::to_string);
    d.list("animations").iter().enumerate().map(name).collect()
}
pub fn read(d: &Doc, clip: usize) -> Result<Source> {
    let a = &d.list("animations")[clip];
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
    ensure!(!curves.is_empty(), "the animation moves no bones");
    let nodes = d.nodes();
    ensure!(curves.iter().all(|c| c.times.is_sorted()), "the times of a curve run backwards");
    let first = curves.iter().map(|c| c.times[0]).fold(f32::MAX, f32::min);
    let last = curves.iter().map(|c| *c.times.last().unwrap()).fold(0.0, f32::max);
    let rate = 60.0;
    ensure!(last - first < LONGEST, "it lasts {:.0} s, more than {LONGEST} s are not possible", last - first);
    let n = ((last - first) * rate).round() as usize + 1;
    ensure!(n * nodes.len() < 1 << 26, "it moves too many objects for its length");
    let mut by: HashMap<usize, Vec<&Curve>> = HashMap::new();
    curves.iter().for_each(|c| by.entry(c.node).or_default().push(c));
    let mut s = Source {
        names: nodes.iter().map(|n| n.name.clone()).collect(),
        parent: nodes.iter().map(|n| n.parent.map_or(-1, |p| p as i32)).collect(),
        rate,
        rest: vec![],
        frames: (0..n).map(|k| pose(d, &nodes, &by, first + k as f32 / rate)).collect(),
    };
    s.rest = bind(d, &nodes)?;
    // Was VRM über die Knochen weiß, zählt mehr als ihr Name
    let known = slots(&s.names);
    for (slot, index, name) in vrm::bones(d) {
        if let Some(i) = nodes.iter().position(|n| n.index == index).filter(|i| known[*i] != Some(slot)) {
            s.names[i] = name;
        }
    }
    s.check()?;
    Ok(s)
}
fn part(m: &Mat4) -> Place {
    let (_, r, t) = m.to_scale_rotation_translation();
    (r.normalize(), t)
}
/// Bindung aus den Häuten, sonst die Lage der Knoten in der Datei
fn bind(d: &Doc, nodes: &[Node]) -> Result<Vec<Place>> {
    let mut out: Vec<Place> = nodes.iter().map(|n| part(&n.global)).collect();
    let at: HashMap<usize, usize> = nodes.iter().enumerate().map(|(i, n)| (n.index, i)).collect();
    for (n, s) in nodes.iter().filter_map(|n| n.skin.map(|s| (n, s))) {
        let skin = d.list("skins").get(s).context("the skin is missing in the file")?;
        let Some(m) = index(&skin["inverseBindMatrices"]) else { continue };
        for (j, m) in skin["joints"].as_array().map_or(&[][..], |a| a).iter().zip(d.vecs::<16>(m)?) {
            if let Some(i) = index(j).and_then(|j| at.get(&j)) {
                out[*i] = part(&(n.global * Mat4::from_cols_array(&m).inverse()));
            }
        }
    }
    Ok(out)
}
fn pose(d: &Doc, nodes: &[Node], by: &HashMap<usize, Vec<&Curve>>, t: f32) -> Vec<Place> {
    let mut g: Vec<Mat4> = Vec::with_capacity(nodes.len());
    for n in nodes {
        let up = n.parent.map_or(Mat4::IDENTITY, |p| g[p]);
        let own = match by.get(&n.index) {
            None => n.parent.map_or(Mat4::IDENTITY, |p| nodes[p].global).inverse() * n.global,
            Some(c) => {
                let j = &d.list("nodes")[n.index];
                let mut s: Vec3 = floats(&j["scale"], [1.0; 3]).into();
                let mut r = Quat::from_array(floats(&j["rotation"], [0.0, 0.0, 0.0, 1.0]));
                let mut p: Vec3 = floats::<3>(&j["translation"], [0.0; 3]).into();
                for c in c {
                    let v = c.at(t);
                    match c.path.as_str() {
                        "rotation" => r = Quat::from_vec4(v),
                        "scale" => s = v.truncate(),
                        _ => p = v.truncate(),
                    }
                }
                Mat4::from_scale_rotation_translation(s, r.normalize(), p)
            }
        };
        g.push(up * own);
    }
    g.iter().map(part).collect()
}
