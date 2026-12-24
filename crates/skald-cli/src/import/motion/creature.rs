//! Animationen von Wesen, die keine Menschen sind: Ihr eigenes Skelett bleibt, nur die Bindung wird zur Ruhelage.
use super::{Library, Take, animal, curve, gltf, names, shelf, source::Source};
use anyhow::{Context, Result, ensure};
use glam::{Quat, Vec3};
use skald_asset::motion::{BonePose, RawTake, Skeleton, Spot};
use skald_read::gltf::Doc;
use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    path::Path,
};

/// Hat die Aufnahme ein menschliches Skelett?
pub fn human(s: &Source) -> bool {
    super::bones::find(s, &BTreeMap::new()).is_ok()
}
/// Knoten, die in einer Haut Gelenke sind, mit Eltern vor Kindern. Eine Datei nur mit Bewegungen hat keine Haut: dort
/// zählt, was sich bewegt
fn joints(d: &Doc) -> Vec<usize> {
    let used: HashSet<usize> = d
        .list("skins")
        .iter()
        .flat_map(|s| s["joints"].as_array().map_or(vec![], |a| a.iter().filter_map(skald_read::gltf::index).collect()))
        .collect();
    let moved = |a: &serde_json::Value| -> Vec<usize> {
        let all = a["channels"].as_array().map_or(&[][..], |c| c);
        all.iter().filter_map(|c| skald_read::gltf::index(&c["target"]["node"])).collect()
    };
    let used = if used.is_empty() { d.list("animations").iter().flat_map(moved).collect() } else { used };
    let nodes = d.nodes();
    (0..nodes.len()).filter(|i| used.contains(&nodes[*i].index)).collect()
}
/// `name`: so heißen Bewegungen, denen die Datei keinen brauchbaren Namen gibt
pub fn run(dir: &Path, library: &str, d: &Doc, name: &str, credit: &str) -> Result<()> {
    let used = joints(d);
    ensure!(!used.is_empty(), "the file has no skeleton");
    ensure!(used.len() <= 256, "{} bones are too many, the limit is 256", used.len());
    let mut to: Option<(String, Library)> = None;
    let mut before = BTreeSet::new();
    for (i, own) in names::titles(&curve::names(d), name).into_iter().enumerate() {
        let s = match gltf::read(d, i) {
            Ok(s) => s,
            Err(e) => {
                println!("  Note: '{own}' was left out: {e:#}");
                continue;
            }
        };
        let skel = skeleton(&s, &used);
        let raw = RawTake { name: own, source: credit.into(), ..take(&s, &used, &skel) };
        let t = Take::pack(&raw, &skel, 0.0005)?;
        super::report(&t, t.travel(0.0, t.len()).pos.length() / t.len());
        if to.is_none() {
            // Liegen Bewegungen desselben Skeletts da, kommen die neuen dazu
            let found = shelf(dir, library, name, &skel)?;
            before = found.1.takes.keys().cloned().collect();
            to = Some(found);
        }
        if let Some((_, lib)) = &mut to {
            lib.add(t);
        }
    }
    let (own, lib) = to.context("no motion could be read")?;
    super::save(dir, &own, &lib)?;
    // Auch eine eigene Bibliothek für andere Knochen gehört zu der Figur, die gemeint war
    animal::write(dir, library, &own, &lib, &before)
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
        let free = |n: &String| !n.is_empty() && !out.names.contains(n);
        let n = Some(n).filter(free).or_else(|| (k..).map(|k| format!("bone_{k}")).find(free)).unwrap_or_default();
        out.names.push(n);
        out.parent.push(up.map_or(-1, |u| u as i32));
        out.offset.push(back() * (s.rest[*i].1 - up.map_or(Vec3::ZERO, |u| s.rest[used[u]].1)));
    }
    out
}
/// Weg vom obersten Gelenk zu dem, das den Leib trägt, meistens das Becken. In vielen Dateien steht das oberste still,
/// und erst darunter sinkt und wippt das Tier. Die Haltung kennt aber nur einen Ort: Er muss für den Leib stimmen
fn carrier(skel: &Skeleton) -> Vec<usize> {
    let n = skel.len();
    let mut size = vec![1usize; n];
    for i in (0..n).rev().filter(|i| skel.parent[*i] >= 0) {
        size[skel.parent[i] as usize] += size[i];
    }
    let mut way: Vec<usize> =
        (0..n).filter(|i| skel.parent[*i] < 0).max_by_key(|i| (size[*i], n - i)).into_iter().collect();
    while let Some(at) = way.last().copied().filter(|_| way.len() < 4) {
        let kids = (0..n).filter(|i| skel.parent[*i] == at as i32);
        let Some(big) = kids.max_by_key(|i| size[*i]).filter(|b| size[*b] * 5 >= (size[at] - 1) * 4) else { break };
        way.push(big);
    }
    way
}
/// Den Weg am Boden aus den Haltungen nehmen: gleichmäßig vom ersten zum letzten Bild. Was davon abweicht, bleibt in der
/// Haltung. Wer auf der Stelle bleibt, bekommt keinen
fn walk_off(poses: &mut [BonePose], skel: &Skeleton) -> Vec<Spot> {
    let rest = skel.rest();
    let (low, high) = rest.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.y), a.1.max(p.y)));
    let last = poses.len() - 1;
    let far = (poses[last].root - poses[0].root).with_y(0.0);
    let far = if far.length() > 0.12 * (high - low) { far } else { Vec3::ZERO };
    let way: Vec<Spot> = (0..=last).map(|i| Spot { pos: far * (i as f32 / last.max(1) as f32), yaw: 0.0 }).collect();
    poses.iter_mut().zip(&way).for_each(|(p, w)| p.root -= w.pos);
    way
}
fn take(s: &Source, used: &[usize], skel: &Skeleton) -> RawTake {
    let carrier = carrier(skel);
    let main = carrier.last().copied().unwrap_or(0);
    let mut poses: Vec<BonePose> = s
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
            let down: Vec3 = carrier.windows(2).map(|w| turn[w[0]] * skel.offset[w[1]]).sum();
            BonePose {
                root: back() * f[used[main]].1 - down,
                rot: (0..used.len()).map(local).collect(),
                ..Default::default()
            }
        })
        .collect();
    let n = poses.len();
    // Endet sie, wie sie beginnt, ist sie eine Runde
    let way = walk_off(&mut poses, skel);
    let far = (0..used.len()).map(|k| poses[0].rot[k].angle_between(poses[n - 1].rot[k])).fold(0.0, f32::max);
    RawTake { rate: s.rate, looped: far < 0.03, way, down: vec![[true; 2]; n], poses, ..Default::default() }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Oberstes Gelenk steht, darunter wandert das Becken nach vorne und sinkt. Dazu Beine, Rücken und Kopf
    fn horse() -> (Source, Vec<usize>) {
        let at =
            [[0.0, 0.0, 0.0], [0.0, 1.0, -0.5], [0.1, 0.5, -0.5], [-0.1, 0.5, -0.5], [0.0, 1.0, 0.5], [0.0, 1.5, 1.0]];
        let rest: Vec<(Quat, Vec3)> = at.iter().map(|p| (Quat::IDENTITY, Vec3::from(*p))).collect();
        let frame = |i: usize| {
            let by = Vec3::new(0.0, -0.02, 0.1) * i as f32;
            rest.iter().enumerate().map(|(k, p)| (p.0, if k == 0 { p.1 } else { p.1 + by })).collect()
        };
        let s = Source {
            names: ["root", "pelvis", "leg_l", "leg_r", "back", "head"].map(String::from).into(),
            parent: vec![-1, 0, 1, 1, 1, 4],
            rate: 10.0,
            frames: (0..11).map(frame).collect(),
            rest: rest.clone(),
        };
        (s, (0..6).collect())
    }
    #[test]
    fn the_body_goes_where_the_pelvis_goes() {
        let (s, used) = horse();
        let skel = skeleton(&s, &used);
        assert_eq!(carrier(&skel)[..2], [0, 1]);
        let t = take(&s, &used, &skel);
        assert!(t.way[10].pos.distance(Vec3::NEG_Z) < 1e-4, "{:?}", t.way[10]);
        let mut places = vec![];
        skel.places(&t.poses[10], &mut places);
        // Das Becken sank um 20 cm und steht vom Weg aus dort, wo es begann
        assert!(places[1].1.distance(Vec3::new(0.0, 0.8, 0.5)) < 1e-4, "{}", places[1].1);
    }
}
