//! Zwei Dinge am selben Ort: doppelt hingestellt oder tief ineinander geschoben.
use super::{
    Finding, Ground,
    stand::{BURIED, REMOVE},
};
use crate::see::{
    name::{label, named},
    space::Body,
};
use rayon::prelude::*;

/// Dasselbe Modell zweimal an derselben Stelle
pub fn doubled(g: &Ground) -> Vec<Finding> {
    /// Abstand als Anteil der Größe
    const NEAR: f32 = 0.02;
    let mut out = vec![];
    for (i, a) in g.space.bodies.iter().enumerate() {
        for j in g.space.near(a.lo, a.hi).into_iter().filter(|j| *j > i) {
            let b = &g.space.bodies[j];
            let (Some(x), Some(y)) = (g.w.get(a.id), g.w.get(b.id)) else { continue };
            let size = a.size().length().max(1e-3);
            let far = a.lo.distance(b.lo).max(a.hi.distance(b.hi)) / size;
            if x.model == y.model && far < NEAR && x.rot.angle_between(y.rot) < 0.03 {
                let text = format!("the same model stands in the same place as {}", label(g.w, x));
                out.push(Finding::new("doubled", y, far, NEAR, text).fix("remove one of the two".into()));
            }
        }
    }
    out
}
/// Dinge, die zum größten Teil in einem anderen aus fremdem Material stecken. Fels in Fels ist gewollt, ebenso
/// Namenloses, das noch herausschaut: Steine, Wurzeln und Tropfsteine stecken in ihrer Wand.
pub fn overlaps(g: &Ground) -> Vec<Finding> {
    const MOST: f32 = 0.7;
    let one = |a: &Body| {
        let e = g.w.get(a.id).filter(|e| !g.w.is_carried(e.id))?;
        let points = a.samples(120);
        if points.is_empty() || a.soft || a.land() {
            return None;
        }
        let near = g.space.near(a.lo, a.hi).into_iter().map(|j| &g.space.bodies[j]);
        let (part, b) = near
            .filter(|b| b.id != a.id && !b.soft && !b.land() && b.size().length() > a.size().length() * 0.5)
            .filter(|b| !b.shape.materials.iter().any(|m| a.shape.materials.contains(m)))
            .map(|b| (points.iter().filter(|p| b.holds(p.0)).count() as f32 / points.len() as f32, b))
            .max_by(|x, y| x.0.total_cmp(&y.0))?;
        let other = label(g.w, g.w.get(b.id)?);
        if part >= BURIED && !named(e) {
            let text = format!("{:.0} % of it is inside {other}", part * 100.0);
            return Some(Finding::new("buried", e, part, BURIED, text).fix(REMOVE.into()));
        }
        (part > MOST && named(e)).then(|| {
            Finding::new("overlaps", e, part, MOST, format!("{:.0} % of it is inside {other}", part * 100.0))
                .fix(format!("move it out of {other}, or remove it"))
        })
    };
    g.space.bodies.par_iter().filter_map(one).collect()
}
