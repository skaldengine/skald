//! Die Arbeitsliste der Geometrie: welche Dinge die Karte überhaupt prüfen soll, von nah nach fern.
use super::world::Scene;
use crate::res::Resources;
use glam::Vec3;

/// Je Eintrag Nummer des Dings und erster von bis zu 32 Brocken seines Netzes
pub fn list(res: &Resources, s: &Scene) -> Vec<[u32; 2]> {
    let mut work: Vec<[u32; 2]> = vec![];
    let mut order: Vec<(f32, u32, u32)> = vec![];
    for (k, (i, thing)) in s.table.iter().zip(s.things).enumerate() {
        if thing.skinned.is_some_and(|n| !s.skins.get(&n).is_some_and(|p| p.seen)) {
            continue;
        }
        let g = &res.meshes[i.mesh as usize].gpu;
        let b = Vec3::from_slice(&g.sphere[..3]);
        let at = thing.xform.transform_point3(b);
        let (mid, r) = if i.skinned != 0 {
            (Vec3::from_slice(&i.origin[..3]) + b * i.origin[3], g.sphere[3] * i.scale * 2.2)
        } else {
            (at, g.sphere[3] * i.scale)
        };
        if s.eye.sees(mid, r) {
            order.push((at.distance(s.eye.pos) - g.sphere[3] * i.scale, k as u32, g.chunk_count));
        }
    }
    // Was vorne steht, erspart dem Dahinter das teure Schattieren
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, k, chunks) in order {
        work.extend((0..chunks).step_by(32).map(|c| [k, c]));
    }
    work
}
