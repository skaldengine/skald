//! Nähte finden: Ecken, an denen Flächen mit verschiedener UV, Normale, Farbe oder verschiedenem Material aufeinander
//! treffen. Ein Relief höbe beide Seiten verschieden hoch, dort bliebe ein Riss.
use crate::mesh::{Mesh, unpack_normal};
use std::collections::HashMap;

/// Ab diesem Unterschied gehen zwei Normalen auseinander
const SAME: f32 = 0.9995;

/// Für jede Ecke des Netzes: Liegt sie auf einer Naht?
pub fn seams(m: &Mesh) -> Vec<bool> {
    let mut at: HashMap<[u32; 3], (u32, bool)> = HashMap::with_capacity(m.vertices.len());
    let key = |k: usize| m.vertices[k].pos.map(|x| (x + 0.0).to_bits());
    for (k, v) in m.vertices.iter().enumerate() {
        let e = at.entry(key(k)).or_insert((k as u32, false));
        let w = &m.vertices[e.0 as usize];
        let turned = || unpack_normal(v.normal).dot(unpack_normal(w.normal)) < SAME;
        e.1 |= v.uv != w.uv || v.color != w.color || turned();
    }
    let mut stuff: HashMap<[u32; 3], u32> = HashMap::new();
    let several = m.clusters.first().is_some_and(|f| m.clusters.iter().any(|c| c.counts >> 16 != f.counts >> 16));
    for c in m.clusters.iter().filter(|_| several) {
        for k in &m.cluster_verts[c.vert_off as usize..][..c.verts()] {
            let k = key(*k as usize);
            if *stuff.entry(k).or_insert(c.counts >> 16) != c.counts >> 16 {
                at.get_mut(&k).unwrap().1 = true;
            }
        }
    }
    (0..m.vertices.len()).map(|k| at[&key(k)].1).collect()
}
