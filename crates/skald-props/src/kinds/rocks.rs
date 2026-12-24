//! Felsen in jeder Größe: ein Findling, eine Gruppe, eine Klippe.
use crate::kit::{Kit, Solid};
use glam::{Quat, Vec3};
use skald_asset::{Vertex, make::st};
use skald_start::models::stones;
use std::f32::consts::TAU;

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

/// Findling, der die bestellten Maße genau füllt. `sunk`: so viel seiner Höhe steckt im Boden
fn boulder(k: &mut Kit, at: Vec3, size: Vec3, n: usize, sunk: f32) {
    let seed = k.seed().wrapping_mul(31).wrapping_add((k.r() * 1000.0) as u32);
    let mut m = stones::rock(seed, size * 0.5, n);
    let p = |v: &Vertex| Vec3::from(v.pos);
    let lo = m.vertices.iter().map(p).fold(Vec3::MAX, Vec3::min);
    let hi = m.vertices.iter().map(p).fold(Vec3::MIN, Vec3::max);
    let turn = Quat::from_rotation_y(k.r() * if size.x == size.z { TAU } else { 0.3 });
    for v in &mut m.vertices {
        let q = (Vec3::from(v.pos) - lo) / (hi - lo) - V(0.5, 0.0, 0.5);
        let q = at + turn * (V(q.x, q.y * (1.0 + sunk) - sunk, q.z) * size);
        // Moos gehört zum Alter, der Fuß liegt im Schatten
        v.color[3] = (v.color[3] as f32 * (0.15 + 0.85 * k.wear)) as u8;
        v.color[0] = (v.color[0] as f32 * (1.0 - 0.25 * st(0.25, 0.0, q.y))) as u8;
        v.pos = q.into();
    }
    m.smooth(0);
    k.add(m);
}
pub fn rock(k: &mut Kit) {
    let n = 44 + (k.size.max_element() * 6.0).min(36.0) as usize;
    let size = k.size;
    boulder(k, Vec3::ZERO, size, n, 0.16);
    k.solid(Solid::Mesh);
}
/// Mehrere Felsen, die aneinander lehnen
pub fn rocks(k: &mut Kit) {
    let s = k.size;
    boulder(k, V(-s.x * 0.16, 0.0, 0.0), V(s.x * 0.62, s.y, s.z * 0.78), 48, 0.2);
    boulder(k, V(s.x * 0.24, 0.0, s.z * 0.10), V(s.x * 0.50, s.y * 0.66, s.z * 0.70), 40, 0.2);
    for i in 0..7 {
        let a = i as f32 / 7.0 * TAU + k.s() * 0.4;
        let own = s.x * 0.13 * (0.5 + k.r());
        let size = V(own, own * 0.7, own * k.vary(0.85, 0.2));
        boulder(k, V(a.cos() * s.x * 0.43, 0.0, a.sin() * s.z * 0.41), size, 14, 0.3);
    }
    k.solid(Solid::Mesh);
}
/// Felswand aus gestapelten Klippen, die Rückseite darf im Hang stecken
pub fn cliff(k: &mut Kit) {
    let s = k.size;
    let n = (s.x / s.y * 2.2).ceil().clamp(2.0, 9.0) as usize;
    for i in 0..n {
        let x = s.x * 0.86 * ((i as f32 + 0.5) / n as f32 - 0.5);
        let high = if i == n / 2 { s.y } else { s.y * (0.72 + 0.26 * k.r()) };
        let wide = s.x / n as f32 * 1.75;
        let (z, deep) = (k.s() * s.z * 0.12, s.z * k.vary(0.84, 0.1));
        boulder(k, V(x, 0.0, z), V(wide.min(s.x), high, deep), 60, 0.12);
    }
    k.solid(Solid::Mesh);
}
