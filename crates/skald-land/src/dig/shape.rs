//! Die Gestalt eines Lochs: Mulde, Grube mit steiler Wand, Krater mit Wall, ebene Fläche.
use crate::noise::{fbm, smooth};
use glam::Vec2;

/// So weit reicht der Wall um einen Krater, in Halbmessern
const WALL: f32 = 1.75;
/// So sehr weicht ein Rand vom Kreis ab: Nichts, was aus der Erde kommt, ist rund wie eine Schüssel
const UNEVEN: f32 = 0.1;
const SEED: u32 = 0xD16;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dig {
    pub at: Vec2,
    pub radius: f32,
    /// So tief wird es in der Mitte, in Metern. Negativ: ein Haufen
    pub depth: f32,
    /// Anteil des Halbmessers, der gleich tief ist. Der Rest ist Böschung
    pub flat: f32,
    /// Höhe des Walls ringsum als Anteil der Tiefe
    pub rim: f32,
    /// Bis auf diese Höhe und nicht weiter, aus beiden Richtungen. `depth` ist dann das Meiste, was sich ändert
    pub level: Option<f32>,
}
impl Dig {
    pub fn new(at: Vec2, radius: f32, depth: f32) -> Self {
        Self { at, radius, depth, flat: 0.0, rim: 0.0, level: None }
    }
    /// Weiter weg ändert sich nichts
    pub fn reach(&self) -> f32 {
        self.radius * if self.walled() { WALL } else { 1.0 } / (1.0 - UNEVEN)
    }
    fn walled(&self) -> bool {
        self.rim > 0.0 && self.level.is_none()
    }
    /// Um so viel ändert sich die Höhe hier. `now`: wie hoch der Boden gerade liegt
    pub(super) fn change(&self, p: Vec2, now: impl Fn() -> f32) -> f32 {
        let t = p.distance(self.at) / self.radius.max(0.01);
        if t * (1.0 - UNEVEN) >= if self.walled() { WALL } else { 1.0 } {
            return 0.0;
        }
        if let Some(y) = self.level {
            let k = self.hole(t);
            return if k > 0.0 { (y - now()).clamp(-self.depth.abs(), self.depth.abs()) * k } else { 0.0 };
        }
        let n = fbm(p / (self.radius * 0.7).max(0.5), SEED, 3, 0.6, 0.0).clamp(-1.0, 1.0);
        let t = t * (1.0 + UNEVEN * n);
        let mut by = -self.depth * self.hole(t);
        if self.walled() {
            let wall = smooth(0.68, 1.04, t) * (1.0 - smooth(1.04, WALL, t));
            by += self.depth.abs() * self.rim * wall * (1.0 + 0.5 * n);
        }
        by
    }
    /// 1 in der Mitte, 0 am Rand, an beiden Enden rund
    fn hole(&self, t: f32) -> f32 {
        let flat = self.flat.clamp(0.0, 0.95);
        let u = ((t - flat) / (1.0 - flat)).clamp(0.0, 1.0);
        let s = 1.0 - u * u;
        s * s
    }
}
