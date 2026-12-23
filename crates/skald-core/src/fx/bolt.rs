//! `fx:bolt`: Blitz zwischen zwei Punkten, mit Seitenästen und eigenem Licht.
use super::ribbon::{Glow, Kind, Quad, Ribbon, hue};
use crate::scene::Rng;
use glam::Vec3;
use serde::Deserialize;
use skald_render::Shade;

/// Blitz zwischen zwei Punkten
#[derive(Clone, Deserialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct BoltDesc {
    pub from: Vec3,
    pub to: Vec3,
    #[serde(deserialize_with = "super::hue::rgba")]
    pub color: [f32; 4],
    pub width: f32,
    pub life: f32,
    /// Wie weit er in Metern ausschlägt
    pub jag: f32,
    /// Wie stark er seine Umgebung beleuchtet, 0 = gar nicht
    pub light: f32,
    /// Shader des Spiels statt des Aussehens der Engine, und seine Werte
    pub shader: String,
    pub values: Shade,
}
impl Default for BoltDesc {
    fn default() -> Self {
        Self {
            from: Vec3::ZERO,
            to: Vec3::Y,
            color: [6.0, 9.0, 14.0, 1.0],
            width: 0.06,
            life: 0.25,
            jag: 0.6,
            light: 1.0,
            shader: String::new(),
            values: Shade::new(),
        }
    }
}
pub(super) struct Bolt {
    d: BoltDesc,
    t: f32,
    seed: u64,
}
/// Ein Ast: gezackte Linie von `from` nach `to`
struct Branch {
    from: Vec3,
    to: Vec3,
    jag: f32,
    width: f32,
    /// Helligkeit im Verhältnis zum Hauptast
    bright: f32,
}
impl Bolt {
    pub fn new(mut d: BoltDesc, seed: u64) -> Self {
        d.life = d.life.max(1e-3);
        Self { d, t: 0.0, seed }
    }
    pub fn step(&mut self, dt: f32) -> bool {
        self.t += dt;
        self.t < self.d.life
    }
    /// Eines am Einschlag, eines weiter oben
    pub fn lights(&self) -> Option<[Glow; 2]> {
        let d = &self.d;
        let ((c, p), k) = (hue(d.color), (1.0 - self.t / d.life).max(0.0) * d.light);
        (k > 0.0)
            .then(|| [(d.to + Vec3::Y * 0.6, c, p * 9.0 * k, 26.0), (d.from.lerp(d.to, 0.6), c, p * 5.0 * k, 26.0)])
    }
    pub fn draw(&self, out: &mut Ribbon, cam: Vec3) {
        let d = &self.d;
        out.wear(&d.shader, &d.values);
        // Alle paar hundertstel Sekunden springt der Blitz in eine neue Form
        let mut r = Rng(self.seed.wrapping_add((self.t / 0.045) as u64 * 7919) | 1);
        let main = Branch { from: d.from, to: d.to, jag: d.jag, width: d.width, bright: 1.0 };
        let main = self.branch(out, cam, main, &mut r);
        let len = d.from.distance(d.to);
        for _ in 0..5 {
            let i = r.range(0.1, 0.8) * main.len() as f32;
            let from = main[i as usize];
            let to = from
                + ((d.to - from).normalize_or(-Vec3::Y)
                    + Vec3::new(r.range(-1.0, 1.0), r.range(-0.5, 0.5), r.range(-1.0, 1.0)) * 0.9)
                    * len
                    * r.range(0.08, 0.26);
            self.branch(out, cam, Branch { from, to, jag: d.jag * 0.45, width: d.width * 0.5, bright: 0.45 }, &mut r);
        }
    }
    /// Zeichnet einen Ast und gibt seine Punkte zurück.
    fn branch(&self, out: &mut Ribbon, cam: Vec3, b: Branch, r: &mut Rng) -> Vec<Vec3> {
        let p = b.zigzag(r);
        let fade = (1.0 - self.t / self.d.life).clamp(0.0, 1.0);
        let mut c = self.d.color;
        c[3] = c[3] * b.bright * fade * r.range(0.6, 1.0);
        let side = |i: usize| {
            (p[(i + 1).min(p.len() - 1)] - p[i.max(1) - 1]).cross(cam - p[i]).normalize_or(Vec3::X) * b.width * 5.0
        };
        for i in 0..p.len() - 1 {
            let (s, e) = (side(i), side(i + 1));
            let (x, y) = (i as f32 / p.len() as f32, (i + 1) as f32 / p.len() as f32);
            out.quad(
                Kind::Bolt,
                Quad {
                    at: [p[i] - s, p[i + 1] - e, p[i + 1] + e, p[i] + s],
                    uv: [[x, -1.0], [y, -1.0], [y, 1.0], [x, 1.0]],
                    seed: [x, y],
                    color: [c, c],
                },
            );
        }
        p
    }
}
impl Branch {
    /// Immer wieder in der Mitte knicken, jedes Mal schwächer
    fn zigzag(&self, r: &mut Rng) -> Vec<Vec3> {
        let mut p = vec![self.from, self.to];
        let mut j = self.jag;
        while p.len() < 48 {
            let mut q = Vec::with_capacity(p.len() * 2);
            for s in p.windows(2) {
                let off = Vec3::new(r.range(-1.0, 1.0), r.range(-0.6, 0.6), r.range(-1.0, 1.0)) * j;
                q.extend([s[0], (s[0] + s[1]) * 0.5 + off]);
            }
            q.push(self.to);
            (p, j) = (q, j * 0.52);
        }
        p
    }
}
