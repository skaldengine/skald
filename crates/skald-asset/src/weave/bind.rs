//! Ecken des Modells an das Rechennetz hängen.
use super::{
    Knot, Thread,
    knots::{Grid, bary, place},
};
use crate::Figure;
use glam::Vec3;
use rayon::prelude::*;

pub(super) fn threads(m: &Figure, of: impl Fn(u32) -> bool, knots: &[Knot], tris: &[[u32; 3]]) -> Vec<Thread> {
    let mut own = vec![false; m.vertices.len()];
    for c in m.clusters.iter().filter(|c| of(c.counts >> 16)) {
        let v = c.vert_off as usize;
        m.cluster_verts[v..v + (c.counts & 0xff) as usize].iter().for_each(|i| own[*i as usize] = true);
    }
    for (t, k) in m.rt_indices.chunks_exact(3).zip(&m.rt_materials) {
        if of(*k) {
            t.iter().for_each(|i| own[*i as usize] = true);
        }
    }
    let at = |k: u32| Vec3::from(knots[k as usize].pos);
    let longest = tris.iter().flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]);
    let size = longest.map(|(a, b)| at(a).distance(at(b))).fold(0.01, f32::max);
    let mut grid = Grid::new(size);
    for (i, t) in tris.iter().enumerate() {
        grid.put((at(t[0]) + at(t[1]) + at(t[2])) / 3.0, i as u32);
    }
    let ids: Vec<u32> = (0..own.len() as u32).filter(|i| own[*i as usize]).collect();
    ids.into_par_iter()
        .map(|vertex| {
            let p = place(&m.vertices[vertex as usize]);
            let on = |t: u32| {
                let k = tris[t as usize];
                let c = k.map(at);
                let w = bary(p, c);
                (p.distance_squared(c[0] * w[0] + c[1] * w[1] + c[2] * w[2]), k, w, t)
            };
            let best = grid.near(p).map(on).min_by(|a, b| a.0.total_cmp(&b.0));
            // Ein Zipfel ohne eigenes Dreieck hängt am nächsten überhaupt
            let (_, k, w, tri) =
                best.unwrap_or_else(|| (0..tris.len() as u32).map(on).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap());
            let q = w.map(|x| (x * 255.0).round() as u8);
            Thread {
                vertex,
                knots: [k[0] as u16, k[1] as u16, k[2] as u16, tri as u16],
                weights: [q[0], q[1], q[2], 0],
            }
        })
        .collect()
}
