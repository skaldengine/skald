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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn things_land_on_the_grid() {
        let v = grid(Vec3::new(0.13, 5.02, 1.0), Vec3::new(1.0, 0.4, 0.0), [true, false, true], 0.25);
        assert!((Vec3::new(0.13, 5.02, 1.0) + v).abs_diff_eq(Vec3::new(1.25, 5.02, 1.0), 1e-5), "{v}");
        assert_eq!(step(0.37, 0.0), 0.37);
    }
}
