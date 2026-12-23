//! Die Arbeitsliste der Geometrie: welche Dinge die Karte überhaupt prüfen soll, von nah nach fern.
use super::world::Scene;
use crate::res::Resources;
use glam::Vec3;
use rayon::prelude::*;

/// Je Eintrag Nummer des Dings und erster von bis zu 32 Brocken seines Netzes
pub fn list(res: &Resources, s: &Scene) -> Vec<[u32; 2]> {
    // Was vorne steht, erspart dem Dahinter das teure Schattieren. Bei Gleichstand zählt die Nummer, damit nichts
    // flimmert
    let mut order: Vec<(f32, u32)> = (0..s.things.len())
        .into_par_iter()
        .with_min_len(1024)
        .filter_map(|k| Some((near(res, s, k)?, k as u32)))
        .collect();
    order.par_sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let chunks = |k: u32| res.meshes[s.table[k as usize].mesh as usize].gpu.chunk_count;
    order.iter().flat_map(|(_, k)| (0..chunks(*k)).step_by(32).map(|c| [*k, c])).collect()
}
/// Abstand eines Dings, das im Blick ist
fn near(res: &Resources, s: &Scene, k: usize) -> Option<f32> {
    let (i, thing) = (&s.table[k], &s.things[k]);
    if thing.skinned.is_some_and(|n| !s.skins.get(&n).is_some_and(|p| p.seen)) {
        return None;
    }
    let g = &res.meshes[i.mesh as usize].gpu;
    let b = Vec3::from_slice(&g.sphere[..3]);
    let at = thing.xform.transform_point3(b);
    let (mid, r) = if i.skinned != 0 {
        (Vec3::from_slice(&i.origin[..3]) + b * i.origin[3], g.sphere[3] * i.scale * 2.2)
    } else {
        (at, g.sphere[3] * i.scale)
    };
    s.eye.sees(mid, r).then(|| at.distance(s.eye.pos) - g.sphere[3] * i.scale)
}
