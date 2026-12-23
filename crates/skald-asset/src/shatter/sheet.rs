//! Scheiben ohne Rückseite: Zum Zerbrechen bekommen sie eine Dicke. Zu sehen ist von der danach nur die Bruchkante, sonst
//! träfe ein Blick jede Scherbe zweimal.
use super::solid::{Solid, Tri};
use crate::{RawMesh, Vertex, mesh::loose_parts, pack_normal, unpack_normal};
use glam::Vec3;
use std::collections::{HashMap, HashSet};

/// Nummern der beiden Materialien, die nur beim Schneiden gelten
#[derive(Clone, Copy)]
pub(super) struct Thick {
    back: u32,
    /// Was im Rahmen steckte
    rim: u32,
}
impl Thick {
    /// Was von einem Stück ins Netz kommt. `inside`: Material der Kanten
    pub fn seen(self, s: &Solid, inside: u32) -> Solid {
        let (back, rim) = (self.back, self.rim);
        let kept = s.iter().filter(|t| t.face >= 0 || t.mat != back);
        kept.map(|t| Tri { mat: if t.face < 0 && t.mat == rim { inside } else { t.mat }, ..*t }).collect()
    }
    /// Reicht das Stück bis an den alten Rand?
    pub fn at_rim(self, s: &Solid) -> bool {
        s.iter().any(|t| t.face < 0 && t.mat == self.rim)
    }
}

/// Alle offenen Teile um `deep` Meter nach hinten verdicken. Geschlossene bleiben, wie sie sind
pub(super) fn thicken(m: &RawMesh, deep: f32) -> (RawMesh, Thick) {
    let mut out = m.clone();
    let of = Thick { back: m.materials.len() as u32, rim: m.materials.len() as u32 + 1 };
    // Namen, die kein Spiel vergeben kann: Unter ihnen kommt nichts ins fertige Netz
    out.materials.extend(["\0back".into(), "\0rim".into()]);
    let mut spots = HashMap::new();
    let id: Vec<u32> = (m.vertices.iter())
        .map(|v| {
            let next = spots.len() as u32;
            *spots.entry((Vec3::from(v.pos) * 2e4).round().as_ivec3()).or_insert(next)
        })
        .collect();
    let tri = |t: usize| [0, 1, 2].map(|k| m.indices[t * 3 + k] as usize);
    let edges = |t: usize| [(0, 1), (1, 2), (2, 0)].map(|(a, b)| (tri(t)[a], tri(t)[b]));
    let all = 0..m.tri_material.len();
    let have: HashSet<_> = all.clone().flat_map(|t| edges(t).map(|(a, b)| (id[a], id[b]))).collect();
    let bare = |(a, b): &(usize, usize)| id[*a] != id[*b] && !have.contains(&(id[*b], id[*a]));
    let part = loose_parts(&m.indices, &m.vertices);
    let open: HashSet<usize> = all.clone().filter(|t| edges(*t).iter().any(bare)).map(|t| part[t]).collect();
    // Nach hinten geht es gegen die mittlere Richtung aller Dreiecke an einer Stelle
    let mut way = vec![Vec3::ZERO; spots.len()];
    let pos = |i: usize| Vec3::from(m.vertices[i].pos);
    for t in all.clone().filter(|t| open.contains(&part[*t])) {
        let [a, b, c] = tri(t);
        let n = (pos(b) - pos(a)).cross(pos(c) - pos(a));
        [a, b, c].iter().for_each(|i| way[id[*i] as usize] += n);
    }
    let behind = |i: usize| pos(i) - way[id[i] as usize].normalize_or_zero() * deep;
    let mut copy = HashMap::new();
    for t in all.filter(|t| open.contains(&part[*t])) {
        let mut twin = |i: usize| {
            *copy.entry(i).or_insert_with(|| {
                let v = &m.vertices[i];
                out.vertices.push(Vertex {
                    pos: behind(i).into(),
                    normal: pack_normal(-unpack_normal(v.normal)),
                    tangent: 0,
                    ..*v
                });
                out.vertices.len() as u32 - 1
            })
        };
        let [a, b, c] = tri(t);
        out.indices.extend([twin(a), twin(c), twin(b)]);
        out.tri_material.push(of.back);
        for (a, b) in edges(t).into_iter().filter(bare) {
            let q = [pos(b), pos(a), behind(a), behind(b)];
            let (n, long) = ((q[1] - q[0]).cross(q[2] - q[0]).normalize_or(Vec3::Y), q[0].distance(q[1]));
            let first = out.vertices.len() as u32;
            for (p, uv) in q.iter().zip([[0.0, 0.0], [long, 0.0], [long, deep], [0.0, deep]]) {
                let color = m.vertices[a].color;
                out.vertices.push(Vertex { pos: (*p).into(), normal: pack_normal(n), tangent: 0, uv, color });
            }
            out.indices.extend([0, 1, 2, 0, 2, 3].map(|k| first + k));
            out.tri_material.extend([of.rim; 2]);
        }
    }
    (out, of)
}
