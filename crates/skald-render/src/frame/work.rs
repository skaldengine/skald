//! Die Arbeitsliste der Geometrie: welche Dinge die Karte überhaupt prüfen soll, von nah nach fern.
use super::world::Scene;
use crate::{res::Resources, view::I_CLEAR};
use glam::Vec3;

/// Je Eintrag Nummer des Dings und erster von bis zu 32 Brocken seines Netzes
pub fn list(res: &Resources, s: &Scene) -> Vec<[u32; 2]> {
    let mut work: Vec<[u32; 2]> = vec![];
    // Was vorne steht, erspart dem Dahinter das teure Schattieren
    let mut order: Vec<(f32, u32)> = s
        .things
        .iter()
        .zip(s.table)
        .enumerate()
        .map(|(k, (i, g))| {
            let b = &res.meshes[i.mesh as usize].gpu.sphere;
            (i.xform.transform_point3(Vec3::from_slice(&b[..3])).distance(s.eye.pos) - b[3] * g.scale, k as u32)
        })
        .collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, k) in order {
        let (i, thing) = (&s.table[k as usize], &s.things[k as usize]);
        // Glas zeichnen Strahlen, siehe `glass/`
        if i.flags & I_CLEAR != 0 {
            continue;
        }
        if thing.skinned.is_some_and(|n| !s.skins.get(&n).is_some_and(|p| p.seen)) {
            continue;
        }
        let g = &res.meshes[i.mesh as usize].gpu;
        let b = Vec3::from_slice(&g.sphere[..3]);
        let (mid, r) = if i.skinned != 0 {
            (Vec3::from_slice(&i.origin[..3]) + b * i.origin[3], g.sphere[3] * i.scale * 2.2)
        } else {
            (thing.xform.transform_point3(b), g.sphere[3] * i.scale)
        };
        if s.eye.sees(mid, r) {
            work.extend((0..g.chunk_count).step_by(32).map(|c| [k, c]));
        }
    }
    work
}
