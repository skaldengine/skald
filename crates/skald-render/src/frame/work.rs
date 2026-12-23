//! Die Arbeitsliste der Geometrie: welche Dinge die Karte überhaupt prüfen soll, von nah nach fern.
use super::world::Scene;
use crate::res::Resources;
use glam::Vec3;
use skald_work::gather;

/// So viele Dinge prüft ein Kern am Stück
const GRAIN: usize = 512;

/// Je Eintrag Nummer des Dings und erster von bis zu 32 Brocken seines Netzes
pub fn list(res: &Resources, s: &Scene) -> Vec<[u32; 2]> {
    let mut order = gather(s.things.len(), GRAIN, |r, out| out.extend(r.filter_map(|k| seen(res, s, k))));
    // Was vorne steht, erspart dem Dahinter das teure Schattieren. Gleich weit: in der Reihenfolge der Dinge
    order.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut work: Vec<[u32; 2]> = Vec::with_capacity(order.len());
    for (_, k, chunks) in order {
        work.extend((0..chunks).step_by(32).map(|c| [k, c]));
    }
    work
}
/// Ist das Ding im Bild? Abstand, Nummer und Zahl der Brocken
fn seen(res: &Resources, s: &Scene, k: usize) -> Option<(f32, u32, u32)> {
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
    s.eye.sees(mid, r).then(|| (at.distance(s.eye.pos) - g.sphere[3] * i.scale, k as u32, g.chunk_count))
}
