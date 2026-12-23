//! Zu welchem losen Teil des Netzes ein Dreieck gehört, für Bruch und Stoff.
use super::Vertex;
use std::collections::HashMap;

/// Je Dreieck die Nummer seines Teils. Ecken am selben Ort zählen als eine
pub(crate) fn loose_parts(idx: &[u32], verts: &[Vertex]) -> Vec<usize> {
    fn root(up: &mut [usize], mut i: usize) -> usize {
        while up[i] != i {
            up[i] = up[up[i]];
            i = up[i];
        }
        i
    }
    let mut same: HashMap<[i64; 3], usize> = HashMap::new();
    let at: Vec<usize> = verts
        .iter()
        .map(|v| {
            let n = same.len();
            *same.entry(v.pos.map(|x| (x as f64 * 2e4).round() as i64)).or_insert(n)
        })
        .collect();
    let mut up: Vec<usize> = (0..same.len()).collect();
    for t in idx.chunks_exact(3) {
        let a = root(&mut up, at[t[0] as usize]);
        for k in [1, 2] {
            let b = root(&mut up, at[t[k] as usize]);
            up[b] = a;
        }
    }
    let mut slot = HashMap::new();
    idx.chunks_exact(3)
        .map(|t| {
            let (r, n) = (root(&mut up, at[t[0] as usize]), slot.len());
            *slot.entry(r).or_insert(n)
        })
        .collect()
}
