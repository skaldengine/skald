//! Richtungen platzsparend ablegen: Normalen und Tangenten auf ein Oktaeder gefaltet in 32 Bit.
use glam::{Vec2, Vec3};

pub fn oct_encode(n: Vec3) -> Vec2 {
    let n = n / (n.x.abs() + n.y.abs() + n.z.abs()).max(1e-9);
    if n.z >= 0.0 {
        Vec2::new(n.x, n.y)
    } else {
        Vec2::new((1.0 - n.y.abs()) * n.x.signum(), (1.0 - n.x.abs()) * n.y.signum())
    }
}
pub fn oct_decode(e: Vec2) -> Vec3 {
    let mut n = Vec3::new(e.x, e.y, 1.0 - e.x.abs() - e.y.abs());
    if n.z < 0.0 {
        let (x, y) = (n.x, n.y);
        n.x = (1.0 - y.abs()) * if x >= 0.0 { 1.0 } else { -1.0 };
        n.y = (1.0 - x.abs()) * if y >= 0.0 { 1.0 } else { -1.0 };
    }
    n.normalize_or_zero()
}
pub fn pack_normal(n: Vec3) -> u32 {
    let e = (oct_encode(n) * 0.5 + 0.5) * 65535.0;
    (e.x.round() as u32) | (e.y.round() as u32) << 16
}
pub fn unpack_normal(p: u32) -> Vec3 {
    oct_decode(Vec2::new((p & 0xffff) as f32, (p >> 16) as f32) / 65535.0 * 2.0 - 1.0)
}
pub fn pack_tangent(t: Vec3, sign: f32) -> u32 {
    (pack_normal(t) & !1) | (sign < 0.0) as u32
}
