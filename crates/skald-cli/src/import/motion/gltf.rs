//! Animationen aus glTF als Aufnahme eines Skeletts: die Lage aller Knoten in festem Takt.
use super::{
    super::{
        curve::{Poses, curves, rest},
        limbs::slots,
        vrm,
    },
    source::{LONGEST, Place, Source},
};
use anyhow::{Context, Result, ensure};
use glam::Mat4;
use skald_read::gltf::{Doc, Node, index};
use std::collections::HashMap;

pub fn read(d: &Doc, clip: usize) -> Result<Source> {
    let curves = curves(d, clip)?;
    ensure!(!curves.is_empty(), "the animation moves no bones");
    let nodes = d.nodes();
    let p = Poses::new(d, &nodes, curves);
    let rate = 60.0;
    let secs = p.last - p.first;
    ensure!(secs < LONGEST, "it lasts {secs:.0} s, more than {LONGEST} s are not possible");
    let n = (secs * rate).round() as usize + 1;
    ensure!(n * nodes.len() < 1 << 25, "it moves too many objects for its length");
    let mut g = rest(&nodes);
    let mut frame = |k: usize| -> Vec<Place> {
        p.at(p.first + k as f32 / rate, &mut g);
        g.iter().map(part).collect()
    };
    let mut s = Source {
        names: nodes.iter().map(|n| n.name.clone()).collect(),
        parent: nodes.iter().map(|n| n.parent.map_or(-1, |p| p as i32)).collect(),
        rate,
        rest: vec![],
        frames: (0..n).map(&mut frame).collect(),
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
