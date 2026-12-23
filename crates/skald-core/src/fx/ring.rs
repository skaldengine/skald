//! `fx:ring`: leuchtender Ring, der über den Boden läuft, oder ein Warnkreis, der sich füllt.
use super::ribbon::{Glow, Kind, Quad, Ribbon, hue};
use glam::Vec3;
use serde::Deserialize;
use skald_render::Shade;
use std::f32::consts::TAU;

/// Leuchtender Ring am Boden. `from == to` ergibt einen Warnkreis, der sich in `life` Sekunden füllt
#[derive(Clone, Deserialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct RingDesc {
    pub pos: Vec3,
    pub from: f32,
    pub to: f32,
    pub width: f32,
    pub life: f32,
    #[serde(deserialize_with = "super::hue::rgba")]
    pub color: [f32; 4],
    /// Shader des Spiels statt des Aussehens der Engine, und seine Werte
    pub shader: String,
    pub values: Shade,
}
impl Default for RingDesc {
    fn default() -> Self {
        Self {
            pos: Vec3::ZERO,
            from: 0.5,
            to: 8.0,
            width: 0.8,
            life: 0.5,
            color: [1.0; 4],
            shader: String::new(),
            values: Shade::new(),
        }
    }
}
pub(super) struct Ring {
    d: RingDesc,
    t: f32,
    /// Höhe des festen Körpers, auf dem er liegt
    floor: f32,
}
/// Stück des Kreises zwischen zwei Winkeln
type Arc = (f32, f32);

impl Ring {
    pub fn new(mut d: RingDesc, floor: Option<Vec3>) -> Self {
        d.life = d.life.max(1e-3);
        Self { floor: floor.map_or(d.pos.y - 1.0, |f| f.y), d, t: 0.0 }
    }
    pub fn step(&mut self, dt: f32) -> bool {
        self.t += dt;
        self.t < self.d.life
    }
    fn is_mark(&self) -> bool {
        self.d.from == self.d.to
    }
    /// Warnkreise leuchten, beleuchten aber nichts
    pub fn light(&self) -> Option<Glow> {
        let d = &self.d;
        (!self.is_mark()).then(|| {
            let (c, p) = hue(d.color);
            (d.pos + Vec3::Y * 0.8, c, p * 4.0 * (1.0 - self.t / d.life).max(0.0).powi(2), d.to + 8.0)
        })
    }
    pub fn draw(&self, out: &mut Ribbon, ground: &dyn Fn(f32, f32) -> f32) {
        let d = &self.d;
        out.wear(&d.shader, &d.values);
        let q = (self.t / d.life).clamp(0.0, 1.0);
        // Punkt am Boden: Winkel, Radius, Höhe darüber
        let on = |a: f32, r: f32, h: f32| {
            let (x, z) = (d.pos.x + a.cos() * r, d.pos.z + a.sin() * r);
            Vec3::new(x, ground(x, z).max(self.floor) + 0.05 + h, z)
        };
        let mark = self.is_mark();
        let r = if mark { d.to } else { d.from + (d.to - d.from) * (1.0 - (1.0 - q).powf(1.7)) };
        let n = ((r * 9.0) as usize).clamp(48, 160);
        let mut c = d.color;
        c[3] *= if mark { (q * 6.0).min(1.0) } else { (1.0 - q).powf(1.2) };
        for i in 0..n {
            let arc = (i as f32 / n as f32 * TAU, (i + 1) as f32 / n as f32 * TAU);
            if mark {
                disc(out, &on, arc, r, q, c);
            } else {
                self.wave(out, &on, arc, r, q, c);
            }
        }
    }
    /// Laufender Ring: Band am Boden, dazu eine stehende Kante
    fn wave(&self, out: &mut Ribbon, on: &impl Fn(f32, f32, f32) -> Vec3, (a, b): Arc, r: f32, q: f32, c: [f32; 4]) {
        let wide = self.d.width;
        let (i, h) = ((r - wide).max(0.0), wide * (0.35 + 0.65 * (1.0 - q)));
        let uv = [[q, 0.0], [q, 0.0], [q, 1.0], [q, 1.0]];
        let (seed, color) = ([a * r, b * r], [c, c]);
        let flat = [on(a, i, 0.0), on(b, i, 0.0), on(b, r, 0.0), on(a, r, 0.0)];
        out.quad(Kind::Ring, Quad { at: flat, uv, seed, color });
        let edge = [on(a, r, 0.0), on(b, r, 0.0), on(b, r + h * 0.35, h), on(a, r + h * 0.35, h)];
        out.quad(Kind::Edge, Quad { at: edge, uv, seed, color });
    }
}
/// Warnkreis: volle Scheibe aus fünf Bändern, damit sie dem Boden folgt
fn disc(out: &mut Ribbon, on: &impl Fn(f32, f32, f32) -> Vec3, (a, b): Arc, r: f32, q: f32, c: [f32; 4]) {
    for k in 0..5 {
        let (u, v) = (k as f32 / 5.0, (k + 1) as f32 / 5.0);
        out.quad(
            Kind::Mark,
            Quad {
                at: [on(a, r * u, 0.0), on(b, r * u, 0.0), on(b, r * v, 0.0), on(a, r * v, 0.0)],
                uv: [[q, u], [q, u], [q, v], [q, v]],
                seed: [a, b],
                color: [c, c],
            },
        );
    }
}
