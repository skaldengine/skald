use super::{Water, g, hull::Hull};
use crate::basin::Reach;
use rapier3d::prelude::{RigidBody, RigidBodyHandle};

/// Weit über jedem Wasser gibt es nichts zu tun
pub(super) fn near(h: RigidBodyHandle, b: &RigidBody, reach: &mut Reach, water: &Water) -> bool {
    reach.ask(h.into_raw_parts(), g(b.translation()), b.is_sleeping(), water).is_some()
}
/// Gibt es hier nichts zu rechnen? Das Teil ist weit über dem Wasser und trocken, oder es schläft, und das Wasser um es
/// herum steht noch so wie beim letzten Mal. Sonst merkt es sich, wie es jetzt steht
pub(super) fn idle(h: RigidBodyHandle, b: &RigidBody, hull: &mut Hull, reach: &mut Reach, water: &Water) -> bool {
    if hull.fresh || hull.boat.is_some() {
        return false;
    }
    let p = g(b.translation());
    let dry = hull.lift == 0.0;
    let now = if dry { reach.ask(h.into_raw_parts(), p, b.is_sleeping(), water) } else { water(p) };
    if dry && now.is_none() {
        return true;
    }
    let now = now.map(|w| (w.y, w.flow));
    let same = match (now, hull.calm) {
        (Some(a), Some(b)) => (a.0 - b.0).abs() < 1e-3 && a.1.distance_squared(b.1) < 1e-4,
        (None, None) => true,
        _ => false,
    };
    if b.is_sleeping() && same {
        return true;
    }
    hull.calm = now;
    false
}
