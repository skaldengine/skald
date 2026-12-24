//! Schwimmende Tiere: Die Beine rudern im Takt, der Fuß zieht gestreckt nach hinten und kommt angezogen wieder vor.
use super::{
    feet::{Foot, carried},
    gait::Beat,
    plan::Plan,
};
use crate::anim::animator::Frame;
use glam::Vec3;
use std::f32::consts::TAU;

/// Weg eines Fußes gegenüber seiner Ruhelage, in Hüfthöhen: hoch und nach hinten. `q`: 0 = weit vorn, der Zug beginnt
fn stroke(q: f32, hard: f32) -> (f32, f32) {
    let (s, c) = (q * TAU).sin_cos();
    (0.08 + 0.34 * hard * (-s).max(0.0).powf(0.8), (-0.36 * c - 0.05) * hard)
}
/// Alle Füße rudern. `hard`: wie weit sie ausholen, 0..1
pub fn paddle(feet: &mut [Foot], p: &Plan, f: &Frame, b: &Beat, hard: f32) {
    for (k, (x, leg)) in feet.iter_mut().zip(&p.legs).enumerate() {
        let (up, back) = stroke(b.leg(k), hard);
        let want = f.root((leg.home + Vec3::new(0.0, up, back) * p.h) * f.i.scale);
        carried(x, want, p.place(leg.home.z) > 0.0, p, f);
    }
}

#[cfg(test)]
mod tests {
    use super::stroke;
    #[test]
    fn the_foot_pulls_back_stretched_and_returns_tucked() {
        let (front, back) = (stroke(0.0, 1.0), stroke(0.5, 1.0));
        assert!(front.1 < -0.3 && back.1 > 0.25, "{front:?} {back:?}");
        assert!(stroke(0.25, 1.0).0 < 0.1 && stroke(0.75, 1.0).0 > 0.35);
        let far = |k: usize| stroke(k as f32 / 100.0, 1.0);
        assert!((0..100).all(|k| (far(k).0 - far(k + 1).0).abs() < 0.06 && (far(k).1 - far(k + 1).1).abs() < 0.06));
    }
}
