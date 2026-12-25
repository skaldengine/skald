//! Boden, den man sieht, und Boden, der trägt: Beide sollen dort liegen, wo der Held geht.
use super::{Finding, Ground};
use crate::see::walk::{CELL, Walk};
use glam::Vec3;
use std::collections::BTreeMap;

/// Bis `far` Meter vom Start: Dinge ohne Festkörper mitten im Weg, und tragende Flächen, unter denen man ins Leere sieht
pub fn floor(g: &Ground, walk: &Walk, far: f32) -> Vec<Finding> {
    /// Ab so vielen Quadratmetern ist es kein Zufall mehr
    const LEAST: f32 = 1.0;
    const LEAST_GAP: f32 = 2.0;
    const HIGH: f32 = 0.45;
    let (mut inside, mut gap) = (BTreeMap::<u32, (u32, Vec3)>::new(), BTreeMap::<u32, (u32, Vec3)>::new());
    let under = g.w.phys.footing(g.w.height.as_deref(), 0);
    for (k, (y, _)) in &walk.cells {
        let p = walk.start.with_y(*y) + Vec3::new(k.0 as f32, 0.0, k.1 as f32) * CELL;
        if p.distance(walk.start) > far {
            continue;
        }
        // Kniehoch und mehr, aber nichts, worunter man hindurchgeht
        let hit = g.space.ray(p + Vec3::Y * 1.2, Vec3::NEG_Y, 1.2 - HIGH, |b| b.soft || b.land());
        if let Some(b) = hit.and_then(|h| h.body) {
            let e = inside.entry(g.space.bodies[b].id).or_insert((0, p));
            e.0 += 1;
        } else if g.space.drop(p + Vec3::Y * 0.3, 60.0, |_| false).is_none_or(|d| d > 0.6) {
            let by = under.top(p.x, p.z, p.y + 0.1, 1.0).entity;
            gap.entry(by).or_insert((0, p)).0 += 1;
        }
    }
    let m2 = |n: u32| n as f32 * CELL * CELL;
    // Ein grober Festkörper darf ein wenig vom Modell abweichen
    let foot = |id: u32| g.space.body(id).map_or(0.0, |i| g.space.bodies[i].size().x * g.space.bodies[i].size().z);
    let mut out = vec![];
    for (id, (n, p)) in inside {
        let Some(e) = g.w.get(id) else { continue };
        // Lose Teile rollen weg, was eine Figur trägt, geht mit
        let least = if e.body.is_some() { LEAST.max(foot(id) * 0.5) } else { LEAST };
        if m2(n) >= least && e.char.is_none() && !g.w.is_carried(e.id) && e.body.as_ref().is_none_or(|b| b.mass <= 0.0)
        {
            out.push(
                Finding::new("no_collider", e, m2(n), least, format!("characters walk through {:.1} m² of it", m2(n)))
                    .at(p)
                    .fix("add collider = \"box\" or \"mesh\", or accept it if it is soft".into()),
            );
        }
    }
    for (id, (n, p)) in gap {
        let least = LEAST_GAP.max(foot(id) * 0.5);
        if m2(n) < least {
            continue;
        }
        let text = format!("{:.1} m² carry the hero although no ground is visible there", m2(n));
        let f = g.w.get(id).map_or_else(
            || Finding::whole("no_floor", m2(n), least, text.clone()),
            |e| Finding::new("no_floor", e, m2(n), least, text.clone()),
        );
        out.push(f.at(p).fix("put visible ground there or take the collider away".into()));
    }
    out
}
