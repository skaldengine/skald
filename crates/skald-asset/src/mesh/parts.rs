//! Netze in zusammenhängende Teile zerlegen und diese messen.
use super::{MAX_V, Vertex};
use glam::Vec3;
use std::collections::{HashMap, HashSet};

/// Halbmesser der zusammenhängenden Teile, nach Zahl der Dreiecke gemittelt
pub(super) fn part_size(idx: &[u32], verts: &[Vertex], pos_id: &[u32]) -> f32 {
    let (parts, mut sum) = (loose(idx, pos_id), 0.0);
    for p in &parts {
        let (lo, hi) = p
            .iter()
            .map(|i| Vec3::from(verts[*i as usize].pos))
            .fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(p), h.max(p)));
        sum += lo.distance(hi) * 0.5 * p.len() as f32;
    }
    sum / idx.len().max(1) as f32
}

/// Nadeln, Gras und Haare bestehen aus tausenden losen Halmen. Normale Vereinfachung löscht sie
/// einfach, der Baum wäre in der Ferne kahl. Solche Netze werden in ihre Halme zerlegt.
pub(super) fn tufts(idx: &[u32], pos_id: &[u32]) -> Option<Vec<Vec<u32>>> {
    let parts = loose(idx, pos_id);
    // Ein Halm wird nie geteilt, er muss in einen Cluster passen. Kantige Klötze haben je Fläche eigene Ecken
    let fits = |p: &Vec<u32>| p.len() <= MAX_V || p.iter().collect::<HashSet<_>>().len() <= MAX_V;
    let small = parts.iter().all(|p| p.len() / 3 <= 60 && fits(p));
    (parts.len() > 200 && small).then_some(parts)
}

/// In zusammenhängende Teile zerlegen
fn loose(idx: &[u32], pos_id: &[u32]) -> Vec<Vec<u32>> {
    fn root(up: &mut [u32], mut i: u32) -> u32 {
        while up[i as usize] != i {
            up[i as usize] = up[up[i as usize] as usize];
            i = up[i as usize];
        }
        i
    }
    let mut up: Vec<u32> = (0..pos_id.len() as u32).collect();
    for t in idx.chunks_exact(3) {
        let a = root(&mut up, pos_id[t[0] as usize]);
        for k in [1, 2] {
            let b = root(&mut up, pos_id[t[k] as usize]);
            up[b as usize] = a;
        }
    }
    let mut slot: HashMap<u32, usize> = HashMap::new();
    let mut parts: Vec<Vec<u32>> = vec![];
    for t in idx.chunks_exact(3) {
        let r = root(&mut up, pos_id[t[0] as usize]);
        let s = *slot.entry(r).or_insert_with(|| {
            parts.push(vec![]);
            parts.len() - 1
        });
        parts[s].extend_from_slice(t);
    }
    parts
}

fn area(idx: &[u32], verts: &[Vertex]) -> f32 {
    idx.chunks_exact(3)
        .map(|t| {
            let v = [0, 1, 2].map(|k| Vec3::from(verts[t[k] as usize].pos));
            (v[1] - v[0]).cross(v[2] - v[0]).length() * 0.5
        })
        .sum()
}

/// Schuppen, Federn, Ringe: Fallen kleine lose Teile beim Vereinfachen weg, meldet der Vereinfacher kaum Fehler, obwohl
/// ein Loch bleibt. Hier zählt deshalb die verlorene Fläche als Fehler, gemessen an der Größe der Teile.
pub(super) fn missing(from: &[u32], to: &[u32], verts: &[Vertex], pos_id: &[u32]) -> f32 {
    let (a, b) = (area(from, verts), area(to, verts));
    if b > a * 0.85 { 0.0 } else { ((a - b) / count(from, pos_id) as f32).sqrt() * 0.5 }
}

/// Zahl der zusammenhängenden Teile
fn count(idx: &[u32], pos_id: &[u32]) -> usize {
    labels(idx, pos_id).values().max().map_or(1, |n| *n as usize + 1)
}

/// Zu jedem Ort (`pos_id`) die Nummer des zusammenhängenden Teils, zu dem er gehört. Anders als [`loose`] ohne Feld über
/// alle Ecken, denn das läuft für jede kleine Gruppe
pub(super) fn labels(idx: &[u32], pos_id: &[u32]) -> HashMap<u32, u32> {
    fn root(up: &mut HashMap<u32, u32>, mut i: u32) -> u32 {
        while let Some(&n) = up.get(&i).filter(|n| **n != i) {
            i = n;
        }
        up.insert(i, i);
        i
    }
    let mut up: HashMap<u32, u32> = HashMap::new();
    for t in idx.chunks_exact(3) {
        let r = root(&mut up, pos_id[t[0] as usize]);
        for k in 1..3 {
            let q = root(&mut up, pos_id[t[k] as usize]);
            up.insert(q, r);
        }
    }
    // Nach der Reihenfolge der Dreiecke, damit jeder Lauf dieselbe Datei ergibt
    let (mut number, mut out) = (HashMap::new(), HashMap::with_capacity(up.len()));
    for i in idx {
        let p = pos_id[*i as usize];
        let (r, n) = (root(&mut up, p), number.len() as u32);
        out.insert(p, *number.entry(r).or_insert(n));
    }
    out
}
