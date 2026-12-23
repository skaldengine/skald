//! Fertige Netze kleiner machen: unsichtbar feine Stufen weglassen, Ecken von Figuren nach Bedarf ordnen.
use super::Mesh;

/// Stufen weglassen, deren gröberer Ersatz höchstens `eps` Meter abweicht. Das sieht man auch aus 20 cm nicht,
/// spart bei Millionen-Netzen aber den größten Teil des Speichers.
pub(super) fn prune(out: &mut Mesh, eps: f32) {
    let old = std::mem::take(&mut out.clusters);
    let (verts, tris) = (std::mem::take(&mut out.cluster_verts), std::mem::take(&mut out.cluster_tris));
    let mut at = vec![u32::MAX; out.vertices.len()];
    let (mut nv, mut ns, mut nm) = (vec![], vec![], vec![]);
    for mut c in old.into_iter().filter(|c| c.parent_error > eps) {
        let (v, t) = (c.vert_off as usize, c.tri_off as usize);
        (c.vert_off, c.tri_off) = (out.cluster_verts.len() as u32, out.cluster_tris.len() as u32);
        for i in &verts[v..v + c.verts()] {
            let slot = &mut at[*i as usize];
            if *slot == u32::MAX {
                *slot = nv.len() as u32;
                nv.push(out.vertices[*i as usize]);
                if !out.skin.is_empty() {
                    ns.push(out.skin[*i as usize]);
                }
                if !out.morph_of.is_empty() {
                    nm.push(out.morph_of[*i as usize]);
                }
            }
            out.cluster_verts.push(*slot);
        }
        out.cluster_tris.extend_from_slice(&tris[t..t + c.tris()]);
        if c.lod_error <= eps {
            c.lod_error = 0.0;
        }
        out.clusters.push(c);
    }
    (out.vertices, out.skin, out.morph_of) = (nv, ns, nm);
}

/// Ecken so ordnen, dass jede gröbere Stufe mit einem kürzeren Anfang auskommt. Ganz vorne steht das grobe
/// Raytracing-Netz, bei Fell (`fur`) gleich danach das nahe, denn dazwischen lägen sonst alle Haare. Eine ferne Figur verformt dadurch ein paar tausend Ecken statt aller.
pub(super) fn sort_by_need(out: &mut Mesh, far: usize, fur: bool) -> Vec<(f32, u32)> {
    let mut need = vec![0f32; out.vertices.len()];
    for c in &out.clusters {
        for v in &out.cluster_verts[c.vert_off as usize..c.vert_off as usize + c.verts()] {
            need[*v as usize] = need[*v as usize].max(c.parent_error);
        }
    }
    if fur {
        out.rt_indices.iter().for_each(|v| need[*v as usize] = f32::MAX);
    }
    for v in &out.rt_indices[far * 3..] {
        need[*v as usize] = f32::INFINITY;
    }
    let mut order: Vec<u32> = (0..need.len() as u32).collect();
    order.sort_by(|a, b| need[*b as usize].total_cmp(&need[*a as usize]).then(a.cmp(b)));
    let mut at = vec![0u32; order.len()];
    order.iter().enumerate().for_each(|(i, o)| at[*o as usize] = i as u32);
    out.vertices = order.iter().map(|o| out.vertices[*o as usize]).collect();
    out.skin = order.iter().map(|o| out.skin[*o as usize]).collect();
    if !out.morph_of.is_empty() {
        out.morph_of = order.iter().map(|o| out.morph_of[*o as usize]).collect();
    }
    out.cluster_verts.iter_mut().chain(&mut out.rt_indices).for_each(|v| *v = at[*v as usize]);
    // Stützstellen: 40 Fehlergrenzen von fein nach grob
    let mut table = vec![(0.0, order.len() as u32)];
    for k in 0..40 {
        let e = 2e-5 * 1.35f32.powi(k);
        table.push((e, order.partition_point(|o| need[*o as usize] > e) as u32));
    }
    table
}
