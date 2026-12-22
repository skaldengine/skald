//! Abstand zweier Strecken, für Klingen und treffbare Stellen.
use glam::Vec3;

/// Kürzester Abstand zweier Strecken und der Punkt auf der zweiten.
pub fn seg_seg(p1: Vec3, q1: Vec3, p2: Vec3, q2: Vec3) -> (f32, Vec3) {
    let (d1, d2, r) = (q1 - p1, q2 - p2, p1 - p2);
    let (a, e, f) = (d1.dot(d1).max(1e-8), d2.dot(d2).max(1e-8), d2.dot(r));
    let (c, b) = (d1.dot(r), d1.dot(d2));
    let den = a * e - b * b;
    let mut s = if den > 1e-8 { ((b * f - c * e) / den).clamp(0.0, 1.0) } else { 0.0 };
    let t = ((b * s + f) / e).clamp(0.0, 1.0);
    s = ((b * t - c) / a).clamp(0.0, 1.0);
    let y = p2 + d2 * t;
    ((p1 + d1 * s).distance(y), y)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn segments() {
        let (d, p) = seg_seg(Vec3::ZERO, Vec3::X, Vec3::new(0.5, 1.0, -1.0), Vec3::new(0.5, 1.0, 1.0));
        assert!((d - 1.0).abs() < 1e-5 && p.distance(Vec3::new(0.5, 1.0, 0.0)) < 1e-5);
    }
}
