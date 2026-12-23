//! Animationen von Wesen, die keine Menschen sind: Ihr eigenes Skelett bleibt, nur die Bindung wird zur Ruhelage.
use super::{Library, Take, gltf, source::Source};
use anyhow::{Result, ensure};
use glam::{Quat, Vec3};
use skald_asset::{
    gltf::Doc,
    motion::{BonePose, RawTake, Skeleton, Spot},
};
use std::{collections::BTreeMap, path::Path};

/// Hat die Datei ein menschliches Skelett?
pub fn human(file: &Path) -> Result<bool> {
    Ok(super::bones::find(&gltf::read(&Doc::open(file)?, 0)?, &BTreeMap::new()).is_ok())
}
/// Knoten, die in einer Haut Gelenke sind, mit Eltern vor Kindern
fn joints(d: &Doc) -> Vec<usize> {
    let used: Vec<usize> = d
        .list("skins")
        .iter()
        .flat_map(|s| {
            s["joints"].as_array().map_or(vec![], |a| a.iter().filter_map(skald_asset::gltf::index).collect())
        })
        .collect();
    let nodes = d.nodes();
    (0..nodes.len()).filter(|i| used.contains(&nodes[*i].index)).collect()
}
pub fn run(dir: &Path, library: &str, file: &Path, credit: &str) -> Result<()> {
    let d = Doc::open(file)?;
    let used = joints(&d);
    ensure!(!used.is_empty(), "the file has no skeleton");
    let mut lib: Option<Library> = None;
    for (i, name) in gltf::names(&d).iter().enumerate() {
        let s = gltf::read(&d, i)?;
        let skel = skeleton(&s, &used);
        let raw = RawTake { name: super::super::slug(name), source: credit.into(), ..take(&s, &used, &skel) };
        let t = Take::pack(&raw, &skel, 0.0005)?;
        super::report(&t, 0.0);
        lib.get_or_insert_with(|| Library::new(skel)).add(t);
    }
    super::save(dir, library, &lib.unwrap())
}
/// glTF schaut nach +z, Skald nach −z
fn back() -> Quat {
    Quat::from_rotation_y(std::f32::consts::PI)
}
fn up(s: &Source, used: &[usize], i: usize) -> Option<usize> {
    let mut p = s.parent[i];
    while p >= 0 {
        if let Some(k) = used.iter().position(|u| *u == p as usize) {
            return Some(k);
        }
        p = s.parent[p as usize];
    }
    None
}
fn skeleton(s: &Source, used: &[usize]) -> Skeleton {
    let mut out = Skeleton { names: vec![], parent: vec![], offset: vec![] };
    for (k, i) in used.iter().enumerate() {
        let up = up(s, used, *i);
        let n = super::super::slug(&s.names[*i]);
        out.names.push(if n.is_empty() || out.names.contains(&n) { format!("bone_{k}") } else { n });
        out.parent.push(up.map_or(-1, |u| u as i32));
        out.offset.push(back() * (s.rest[*i].1 - up.map_or(Vec3::ZERO, |u| s.rest[used[u]].1)));
    }
    out
}
fn take(s: &Source, used: &[usize], skel: &Skeleton) -> RawTake {
    let poses: Vec<BonePose> = s
        .frames
        .iter()
        .map(|f| {
            let turn: Vec<Quat> = used
                .iter()
                .map(|i| (back() * f[*i].0 * s.rest[*i].0.inverse() * back().inverse()).normalize())
                .collect();
            let local = |k: usize| match skel.parent[k] {
                p if p < 0 => turn[k],
                p => (turn[p as usize].inverse() * turn[k]).normalize(),
            };
            BonePose { root: back() * f[used[0]].1, rot: (0..used.len()).map(local).collect() }
        })
        .collect();
    let n = poses.len();
    // Endet sie, wie sie beginnt, ist sie eine Runde
    let far = (0..used.len()).map(|k| poses[0].rot[k].angle_between(poses[n - 1].rot[k])).fold(0.0, f32::max);
    RawTake {
        rate: s.rate,
        looped: far < 0.03,
        way: vec![Spot::default(); n],
        down: vec![[true; 2]; n],
        poses,
        ..Default::default()
    }
}
