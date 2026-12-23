//! Zufall, der auf jedem Rechner gleich ausfällt.
use serde::{Deserialize, Serialize};

/// Kleiner, überall gleicher Zufallsgenerator.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    pub fn f(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}
/// Weiches Rauschen in der Ebene, 0..1
pub(super) fn noise(x: f32, z: f32, seed: u64) -> f32 {
    let h = |i: i32, j: i32| Rng((i as u32 as u64) << 32 | (j as u32 as u64) ^ seed.wrapping_mul(977)).f();
    let (i, j) = (x.floor(), z.floor());
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (a, b) = (s(x - i), s(z - j));
    let (i, j) = (i as i32, j as i32);
    (h(i, j) * (1.0 - a) + h(i + 1, j) * a) * (1.0 - b) + (h(i, j + 1) * (1.0 - a) + h(i + 1, j + 1) * a) * b
}
