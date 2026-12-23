//! `fx:tracer`: Leuchtspur eines Geschosses, ein kurzer Strich, der von hier nach dort eilt.
use super::ribbon::{Ribbon, streak};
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
            len: 3.0,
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
        // Auf dem Bild immer schmal: in der Ferne nicht dünner als ein Bildpunkt, dicht vor der Kamera nicht dicker als
        // zwei. Nur wer eine breitere Spur bestellt, bekommt sie auch dort
        let most = 0.0022 * (d.width / 0.012).max(1.0);
        let wide = |p: Vec3| d.width.min(p.distance(cam) * most).max(p.distance(cam) * 0.0009);
        // Hinten vergeht er, und je weiter er fliegt, desto schwächer wird er
        let left = 1.0 - 0.75 * (self.at / 70.0).min(1.0);
        let len = a.distance(b);
        let tone = |p: Vec3| {
            let k = 0.1 + 0.9 * (p.distance(a) / len).powi(2);
            [d.color[0], d.color[1], d.color[2], d.color[3] * left * k]
        };
        // Fliegt er an der Kamera vorbei, zählt auch die Stelle, an der er ihr am nächsten ist
        let near = a + way * (cam - a).dot(way).clamp(0.0, len);
        let mut from = a;
        out.wear(&d.shader, &d.values);
        for to in [near, b] {
            if from.distance(to) < 0.02 {
                continue;
            }
            let part = [from.distance(a) / len, to.distance(a) / len];
            streak(out, cam, (from, to), [wide(from), wide(to)], part, [tone(from), tone(to)]);
            from = to;
        }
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
    #[test]
    fn to_nowhere_nothing_flies() {
        let mut fx = crate::fx::Fx::default();
        fx.tracer(TracerDesc { to: Vec3::NAN, ..Default::default() });
        assert!(fx.ribbons(Vec3::ZERO, &|_, _| 0.0).0.is_empty());
    }
    #[test]
    fn stays_thin_before_the_eye() {
        // Handbreit am Auge vorbei: nirgends breiter als ein paar Bildpunkte
        let eye = Vec3::new(0.08, 0.05, -2.0);
        let mut t = Tracer::new(TracerDesc { to: Vec3::NEG_Z * 60.0, ..Default::default() });
        t.at = 3.5;
        let mut v = Ribbon::default();
        t.draw(&mut v, eye);
        assert_eq!(v.verts.len(), 12);
        for q in v.verts.chunks(6) {
            for (a, b) in [(0, 5), (1, 2)] {
                let (a, b) = (Vec3::from(q[a].pos), Vec3::from(q[b].pos));
                let angle = a.distance(b) / ((a + b) * 0.5).distance(eye);
                assert!(angle < 0.012, "{angle}");
            }
        }
    }
}
