//! Wie viel von einem Ding verdeckt ist und wovon: Punkte auf seiner Oberfläche gegen die Tiefe im Bild.
use super::{scan::Scan, space::Space};
use glam::Vec3;
use skald_core::world::{Entity, World};
use std::collections::BTreeMap;

pub struct Hidden {
    /// Anteil der zur Kamera gewandten Punkte im Bild, vor denen etwas anderes steht
    pub share: f32,
    /// Ding, das am meisten verdeckt
    pub by: Option<u32>,
}

/// `None`: Kein Punkt davon liegt im Bild
pub fn hidden(s: &Scan, space: &Space, w: &World, e: &Entity) -> Option<Hidden> {
    let (points, slack) = points(space, e);
    let (mut all, mut lost, mut by) = (0u32, 0u32, BTreeMap::<u32, u32>::new());
    for (p, n) in points {
        // Abgewandte Seiten verdeckt das Ding selbst
        let below = space.soil(p).is_some_and(|y| p.y < y);
        if below || n.is_some_and(|n| n.dot(s.seen.cam - p) <= 0.0) {
            continue;
        }
        let Some((x, y, d)) = s.seen.project(p) else { continue };
        all += 1;
        let (owner, front) = (s.owner_at(x, y), s.seen.depth[(y * s.seen.w + x) as usize]);
        if owner != e.id && owner != 0 && front < d - slack {
            lost += 1;
            *by.entry(owner).or_default() += 1;
        }
    }
    let by = by.into_iter().max_by_key(|(id, n)| (*n, std::cmp::Reverse(*id))).map(|b| b.0);
    // Was an ihm hängt, verdeckt eine Figur nicht
    let by = by.filter(|b| w.get(*b).and_then(|b| b.attach.as_ref()).is_none_or(|a| a.parent != e.id));
    (all > 0).then(|| Hidden { share: lost as f32 / all as f32, by })
}
/// Stellen mit Normale und erlaubter Abstand. Figuren: ihre Gelenke, die haben keine
fn points(space: &Space, e: &Entity) -> (Vec<(Vec3, Option<Vec3>)>, f32) {
    if let Some(c) = &e.char {
        let r = c.desc.radius * e.scale.x;
        let all = c.anim.global.iter().map(|b| b.1).filter(|p| p.is_finite() && p.y > e.pos.y + 0.1);
        return (all.map(|p| (p, None)).collect(), r + 0.1);
    }
    let Some(b) = space.body(e.id).map(|i| &space.bodies[i]) else { return (vec![], 0.0) };
    (b.samples(400).into_iter().map(|(p, n)| (p, Some(n))).collect(), 0.05 + b.shape.error * b.scale * 2.0)
}
