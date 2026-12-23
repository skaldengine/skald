//! Einrasten: auf das Raster, in festen Winkeln und Stufen.
use glam::Vec3;

pub fn step(v: f32, s: f32) -> f32 {
    if s > 0.0 { (v / s).round() * s } else { v }
}
/// Verschiebung so, dass der Ort danach auf dem Raster der Welt liegt, soweit `free` diese Achsen bewegt
pub fn grid(from: Vec3, by: Vec3, free: [bool; 3], s: f32) -> Vec3 {
    let mut out = by;
    for i in 0..3 {
        out[i] = if free[i] { step(from[i] + by[i], s) - from[i] } else { 0.0 };
    }
    out
}
/// Stelle auf dem Raster, die trotzdem auf der Fläche durch `at` bleibt: Auf Böden gibt sie die Höhe vor, an Wänden
/// die Tiefe
pub fn on_plane(at: Vec3, n: Vec3, s: f32) -> Vec3 {
    let mut to = Vec3::new(step(at.x, s), step(at.y, s), step(at.z, s));
    if n.y.abs() > 0.5 {
        to.y = at.y - (n.x * (to.x - at.x) + n.z * (to.z - at.z)) / n.y;
        return to;
    }
    to - n * n.dot(to - at)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn things_land_on_the_grid() {
        let v = grid(Vec3::new(0.13, 5.02, 1.0), Vec3::new(1.0, 0.4, 0.0), [true, false, true], 0.25);
        assert!((Vec3::new(0.13, 5.02, 1.0) + v).abs_diff_eq(Vec3::new(1.25, 5.02, 1.0), 1e-5), "{v}");
        assert_eq!(step(0.37, 0.0), 0.37);
    }
    #[test]
    fn the_grid_never_leaves_the_surface() {
        let at = Vec3::new(0.13, 1.07, 2.4);
        assert!(on_plane(at, Vec3::Y, 0.5).abs_diff_eq(Vec3::new(0.0, 1.07, 2.5), 1e-5));
        assert!(on_plane(at, Vec3::X, 0.5).abs_diff_eq(Vec3::new(0.13, 1.0, 2.5), 1e-5));
        let n = Vec3::new(0.5, 0.8, 0.1).normalize();
        assert!(n.dot(on_plane(at, n, 0.5) - at).abs() < 1e-5);
    }
}
