//! `fx:tracer`: Leuchtspur eines Geschosses, ein kurzer Strich, der von hier nach dort eilt.
use super::ribbon::{Ribbon, beam};
use glam::Vec3;
use serde::Deserialize;
use skald_render::Shade;

#[derive(Clone, Deserialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct TracerDesc {
    pub from: Vec3,
    pub to: Vec3,
    /// m/s. Echte Geschosse sieht man nicht, 300 liest das Auge gut
    pub speed: f32,
    /// Länge des Strichs in Metern
    pub len: f32,
    pub width: f32,
    pub color: [f32; 4],
    /// Shader des Spiels statt des Aussehens der Engine, und seine Werte
    pub shader: String,
    pub values: Shade,
}
impl Default for TracerDesc {
    fn default() -> Self {
        Self {
            from: Vec3::ZERO,
            to: Vec3::NEG_Z,
            speed: 300.0,
            len: 5.0,
            width: 0.012,
            color: [9.0, 5.2, 2.0, 1.0],
            shader: String::new(),
            values: Shade::new(),
        }
    }
}
pub(super) struct Tracer {
    d: TracerDesc,
    /// Zurückgelegter Weg der Spitze
    at: f32,
}
impl Tracer {
    /// Beginnt ein Stück vor der Mündung, sonst ist er im ersten Bild ein Punkt
    pub fn new(mut d: TracerDesc) -> Self {
        // Ohne Tempo käme er nie an und bliebe für immer stehen
        d.speed = d.speed.max(1.0);
        Self { at: d.len * 0.6, d }
    }
    pub fn step(&mut self, dt: f32) -> bool {
        self.at += self.d.speed * dt;
        self.at - self.d.len < self.d.from.distance(self.d.to)
    }
    pub fn draw(&self, out: &mut Ribbon, cam: Vec3) {
        let d = &self.d;
        let (way, all) = ((d.to - d.from).normalize_or_zero(), d.from.distance(d.to));
        let (a, b) = ((self.at - d.len).clamp(0.0, all), self.at.min(all));
        if b - a < 0.05 {
            return;
        }
        let (a, b) = (d.from + way * a, d.from + way * b);
        // In der Ferne nicht dünner als ein Bildpunkt
        let wide = d.width.max((a + b).distance(cam * 2.0) * 0.5 * 0.0009);
        let n = out.verts.len();
        beam(&mut out.verts, cam, (a, b), wide, d.color);
        out.wear(&d.shader, &d.values);
        out.dress(n);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flies_and_ends() {
        let mut t = Tracer::new(TracerDesc { to: Vec3::NEG_Z * 60.0, ..Default::default() });
        let mut n = 0;
        while t.step(1.0 / 60.0) {
            n += 1;
            let mut v = Ribbon::default();
            t.draw(&mut v, Vec3::Y);
            assert!(v.verts.iter().all(|v| v.pos[2] > -60.5));
        }
        assert!((8..=14).contains(&n), "{n}");
    }
}
