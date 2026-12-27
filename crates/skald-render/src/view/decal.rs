use glam::{Mat3, Mat4, Vec3};
use std::sync::Arc;

pub const MAX_DECALS: usize = 8192;
pub const MAX_ON_THING: usize = 24;
pub const FOREVER: f32 = 1e9;

#[derive(Clone, Debug)]
pub struct Decal {
    pub material: Arc<str>,
    pub at: Mat4,
    pub cell: u32,
    pub alpha: f32,
    pub tint: [f32; 3],
    pub glow: f32,
    pub born: f32,
    pub ends: f32,
    pub fade_in: f32,
    pub fade: f32,
    pub seed: f32,
    pub wipe: Option<Wipe>,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Wipe {
    pub reach: [f32; 2],
    pub swing: [f32; 2],
    pub angle: f32,
    pub rate: f32,
    pub rest: f32,
    pub gap: f32,
}
impl Wipe {
    pub fn to(&mut self, angle: f32, dt: f32) {
        let step = angle - self.angle;
        self.angle = angle;
        if step.abs() < 1e-4 {
            self.rest += dt;
            return;
        }
        if self.rest > 0.0 || step.signum() != self.rate.signum() {
            self.gap = std::mem::take(&mut self.rest);
        }
        self.rate = step.signum() * (step.abs() / dt.max(1e-4)).max(self.rate.abs() * 0.98);
    }
    #[cfg(test)]
    fn since(&self, q: f32) -> f32 {
        let (a, [lo, hi], v) = (self.angle, self.swing, self.rate.abs());
        match self.rate > 0.0 {
            true if q <= a => (a - q) / v + self.rest,
            true => (a + q - 2.0 * lo) / v + self.rest + self.gap,
            false if q >= a => (q - a) / v + self.rest,
            false => (2.0 * hi - a - q) / v + self.rest + self.gap,
        }
    }
}
impl Decal {
    pub fn is_mark(&self) -> bool {
        self.wipe.is_none()
    }
    pub fn place(pos: Vec3, dir: Vec3, spin: f32, size: Vec3) -> Mat4 {
        let z = -dir.normalize_or(Vec3::NEG_Y);
        let up = if z.y.abs() > 0.9 { Vec3::NEG_Z } else { Vec3::Y };
        let x = up.cross(z).normalize();
        let turn = Mat3::from_cols(x, z.cross(x), z) * Mat3::from_rotation_z(spin.to_radians());
        let h = size.max(Vec3::splat(1e-3)) * 0.5;
        Mat4::from_translation(pos) * Mat4::from_mat3(turn * Mat3::from_diagonal(h))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wiper_knows_how_long_glass_is_dry() {
        let mut w = Wipe { swing: [0.0, 2.0], ..Default::default() };
        (1..=20).for_each(|k| w.to(k as f32 * 0.1, 0.1));
        assert!((w.since(1.0) - 1.0).abs() < 1e-3, "one second ago on the way up: {}", w.since(1.0));
        (1..=20).for_each(|k| w.to(2.0 - k as f32 * 0.1, 0.1));
        assert!((w.since(1.5) - 1.5).abs() < 1e-2, "on the way down again: {}", w.since(1.5));
        (0..30).for_each(|_| w.to(0.0, 0.1));
        assert!((w.since(1.0) - 4.0).abs() < 1e-2, "resting counts: {}", w.since(1.0));
        (1..=5).for_each(|k| w.to(k as f32 * 0.1, 0.1));
        assert!(w.since(1.0) > 4.0 && w.since(0.2) < 0.4, "ahead still wet: {} {}", w.since(1.0), w.since(0.2));
    }
    #[test]
    fn decal_faces_where_it_came_from() {
        let m = Decal::place(Vec3::new(1.0, 2.0, 3.0), Vec3::NEG_Z, 0.0, Vec3::new(2.0, 4.0, 1.0));
        let at = |p| (m.transform_point3(p) - Vec3::new(1.0, 2.0, 3.0)).to_array().map(|x| (x * 100.0).round() / 100.0);
        assert_eq!(at(Vec3::Z), [0.0, 0.0, 0.5]);
        assert_eq!(at(Vec3::X), [1.0, 0.0, 0.0]);
        assert_eq!(at(Vec3::Y), [0.0, 2.0, 0.0]);
        let m = Decal::place(Vec3::ZERO, Vec3::NEG_Y, 0.0, Vec3::splat(2.0));
        assert!((m.transform_vector3(Vec3::Y) - Vec3::NEG_Z).length() < 1e-5);
        assert!((m.transform_vector3(Vec3::X) - Vec3::X).length() < 1e-5);
    }
}
