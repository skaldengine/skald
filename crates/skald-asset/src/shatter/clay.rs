//! Verzerrter Raum: Hier sind alle Schnitte eben. Zurückgerechnet werden daraus raue, splittrige Bruchflächen, die auf
//! beiden Seiten genau zusammenpassen.
use crate::make::fbm3;
use glam::{DVec3, Vec3};

#[derive(Clone, Copy)]
pub(super) struct Warp {
    /// Maserung und ihre Streckung
    pub grain: DVec3,
    pub stretch: f64,
    pub amount: f32,
    pub waves: f32,
    pub seed: u32,
}
impl Warp {
    fn shift(&self, p: DVec3) -> DVec3 {
        if self.amount <= 0.0 {
            return DVec3::ZERO;
        }
        // Entlang der Maserung ändert sich der Verzug langsam, quer dazu schnell: So entstehen Splitter
        let q = (p + self.grain * p.dot(self.grain) * (1.0 / self.stretch - 1.0)).as_vec3() * self.waves;
        let n = |k: u32| fbm3(q + Vec3::splat(17.3 * k as f32), 4, self.seed * 7 + k) - 0.5;
        let d = Vec3::new(n(0), n(1), n(2)).as_dvec3() * 2.0;
        // Faserenden ragen weit heraus, zur Seite weichen sie kaum aus
        let along = self.grain * d.dot(self.grain);
        (d + along * (self.stretch - 1.0) * 0.5) * self.amount as f64
    }
    pub fn there(&self, p: DVec3) -> DVec3 {
        let q = p + self.shift(p);
        q + self.grain * q.dot(self.grain) * (1.0 / self.stretch - 1.0)
    }
    pub fn back(&self, q: DVec3) -> DVec3 {
        let q = q + self.grain * q.dot(self.grain) * (self.stretch - 1.0);
        let mut p = q;
        for _ in 0..14 {
            p = p * 0.3 + (q - self.shift(p)) * 0.7;
        }
        p
    }
}
