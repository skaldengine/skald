//! Feste Quader für die Tests der Physik.
use super::*;
/// Fester Quader mit halben Kanten `half`
pub fn boxed(p: &mut Phys, id: u32, at: Vec3, half: Vec3) {
    turned(p, id, at, half, Quat::IDENTITY);
}
pub fn turned(p: &mut Phys, id: u32, at: Vec3, half: Vec3, q: Quat) {
    let d = ColliderDesc { shape: "box".into(), size: half.to_array().into(), ..Default::default() };
    p.fixed(id, &d, "", at, q, Vec3::ONE).unwrap();
}
