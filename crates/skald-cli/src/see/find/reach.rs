//! Kommt der Held überallhin, wohin er soll?
use super::{Finding, Ground, p3};
use crate::see::{name::find, walk::Walk};
use anyhow::{Context, Result};
use skald_core::world::Entity;

/// Figuren am Boden, Dinge mit der Marke `goal` und alles aus `more`
pub fn unreachable(g: &Ground, walk: &Walk, hero: u32, more: &[String]) -> Result<Vec<Finding>> {
    let asked = more
        .iter()
        .map(|n| find(g.w, n).with_context(|| format!("reach: '{n}' does not exist")))
        .collect::<Result<Vec<&Entity>>>()?;
    let foot = |e: &&Entity| e.char.as_ref().is_some_and(|c| c.anim.rig.free.is_none() && c.grounded);
    let goal = |e: &&Entity| e.tags.iter().any(|t| t == "goal");
    let all = g.w.entities.iter().filter(|e| e.visible && (foot(e) || goal(e))).chain(asked);
    let mut out: Vec<Finding> = vec![];
    for e in all.filter(|e| e.id != hero) {
        let near = 1.2 + g.space.body(e.id).map_or(0.4, |i| g.space.bodies[i].size().with_y(0.0).length() * 0.5);
        if walk.reaches(e.pos, near) == Some(false) && out.iter().all(|f| f.thing != e.id) {
            let d = walk.start.distance(e.pos);
            let text = format!("no way on foot leads from {:?} to within {near:.1} m of it", p3(walk.start));
            out.push(
                Finding::new("unreachable", e, d, near, text)
                    .fix("open a gap, add steps or a ramp, or move it to walkable ground".into()),
            );
        }
    }
    Ok(out)
}
