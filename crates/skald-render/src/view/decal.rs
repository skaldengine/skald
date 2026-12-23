//! Ein Aufkleber im Bild: Blut, Moos, Risse, Nässe, Runen. Er legt sich auf alles, was in seinem Quader liegt.
use glam::{Mat3, Mat4, Vec3};
use std::sync::Arc;

/// So viele Aufkleber in der Welt und so viele an einem Ding zeigt der Renderer
pub const MAX_DECALS: usize = 8192;
pub const MAX_ON_THING: usize = 24;
/// Für `ends`: bleibt
pub const FOREVER: f32 = 1e9;

#[derive(Clone, Debug)]
pub struct Decal {
    pub material: Arc<str>,
    /// Vom Würfel −1..1 in die Welt, oder ins Modell, wenn er an einem Ding haftet. Die Farbe kommt von +z
    pub at: Mat4,
    /// Welche Form aus der Textur
    pub cell: u32,
    pub alpha: f32,
    pub tint: [f32; 3],
    /// Stärke von `emissive`
    pub glow: f32,
    /// Uhrzeit, zu der er erscheint und verschwunden ist, und wie lange beides dauert
    pub born: f32,
    pub ends: f32,
    pub fade_in: f32,
    pub fade: f32,
    pub seed: f32,
    /// Kein Bild, sondern ein Wischer, der hier Regen von der Scheibe nimmt. `at` ist seine Ruhelage: Drehpunkt, Blatt
    /// entlang +x, nach oben +y
    pub wipe: Option<Wipe>,
}
/// Wo ein Wischer steht und wie er dorthin kam. Daraus folgt für jede Stelle, wie lange sie schon trocken ist
#[derive(Clone, Copy, Debug, Default)]
pub struct Wipe {
    /// Von wo bis wo das Blatt reicht, Meter vom Drehpunkt
    pub reach: [f32; 2],
    /// Zwischen welchen Winkeln er schwingt, der kleinere zuerst, im Bogenmaß
    pub swing: [f32; 2],
    pub angle: f32,
    /// Winkel je Sekunde, mit Vorzeichen der letzten Bewegung. 0: hat sich noch nie bewegt
    pub rate: f32,
    /// Sekunden, die er jetzt schon steht, und wie lange er vor diesem Schlag stand
    pub rest: f32,
    pub gap: f32,
}
impl Wipe {
    /// Er ist nach `dt` Sekunden bei `angle`
    pub fn to(&mut self, angle: f32, dt: f32) {
        let step = angle - self.angle;
        self.angle = angle;
        if step.abs() < 1e-4 {
            self.rest += dt;
            return;
        }
        // Umgekehrt oder losgefahren: Was vor ihm liegt, ist so lange länger nass
        if self.rest > 0.0 || step.signum() != self.rate.signum() {
            self.gap = std::mem::take(&mut self.rest);
        }
        self.rate = step.signum() * (step.abs() / dt.max(1e-4)).max(self.rate.abs() * 0.98);
    }
    /// Wie lange ein Winkel schon frei ist. Gegenstück zu `wiped` in glass_rain.slang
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
    /// Lage aus Ort, Wurfrichtung, Drehung um sie (Grad) und Größe: Breite, Höhe, Tiefe in Metern
    pub fn place(pos: Vec3, dir: Vec3, spin: f32, size: Vec3) -> Mat4 {
        let z = -dir.normalize_or(Vec3::NEG_Y);
        // Oben im Bild zeigt nach oben, auf dem Boden nach −z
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
        // Auf dem Boden: oben im Bild ist −z
        let m = Decal::place(Vec3::ZERO, Vec3::NEG_Y, 0.0, Vec3::splat(2.0));
        assert!((m.transform_vector3(Vec3::Y) - Vec3::NEG_Z).length() < 1e-5);
        assert!((m.transform_vector3(Vec3::X) - Vec3::X).length() < 1e-5);
    }
}
