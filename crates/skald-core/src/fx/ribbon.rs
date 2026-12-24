//! Leuchtende Bänder aus Dreiecken und das Licht, das sie werfen.
use glam::Vec3;
use skald_render::{OwnLook, RibbonVert, Shade};

/// Licht eines Effekts: Ort, Farbe, Stärke, Reichweite
pub type Glow = (Vec3, [f32; 3], f32, f32);

/// Art des Bandes, so wie der Shader sie zählt
#[derive(Clone, Copy)]
pub(super) enum Kind {
    Trail,
    Bolt,
    Ring,
    /// Warnkreis
    Mark,
    /// Stehende Kante des Rings
    Edge,
    /// Ideallinie auf der Straße
    Lane,
}
#[derive(Default)]
pub(super) struct Ribbon {
    pub verts: Vec<RibbonVert>,
    pub looks: Vec<OwnLook>,
    /// Platz darin ab 1, den neue Ecken bekommen
    own: u32,
}
/// Viereck. Ecken 0 und 3 liegen am Anfang des Bandes, 1 und 2 am Ende, `seed` und `color` gelten für Anfang und Ende.
pub(super) struct Quad {
    pub at: [Vec3; 4],
    pub uv: [[f32; 2]; 4],
    pub seed: [f32; 2],
    pub color: [[f32; 4]; 2],
}
impl Ribbon {
    /// Was ab jetzt kommt, zeichnet dieser Shader des Spiels. Leer = die Engine
    pub fn wear(&mut self, shader: &str, values: &Shade) {
        self.own = 0;
        if shader.is_empty() {
            return;
        }
        let known = self.looks.iter().position(|l| l.shader == shader && l.values == *values);
        let k = known.unwrap_or_else(|| {
            self.looks.push(OwnLook { shader: shader.into(), values: values.clone() });
            self.looks.len() - 1
        });
        self.own = k as u32 + 1;
    }
    pub fn quad(&mut self, kind: Kind, q: Quad) {
        for k in [0, 1, 2, 0, 2, 3] {
            let end = usize::from(k == 1 || k == 2);
            self.verts.push(RibbonVert {
                pos: q.at[k].into(),
                kind: kind as u32 as f32,
                color: q.color[end],
                uv: q.uv[k],
                seed: q.seed[end],
                own: self.own,
            });
        }
    }
}
/// Nur richtige Zahlen? Ein Skript kann durch null geteilt haben
pub(super) fn is_real(at: &[Vec3], n: &[f32]) -> bool {
    at.iter().all(|p| p.is_finite()) && n.iter().all(|x| x.is_finite())
}
/// Farbe auf 1 gebracht, dazu ihre Stärke
pub(super) fn hue(c: [f32; 4]) -> ([f32; 3], f32) {
    let m = c[0].max(c[1]).max(c[2]).max(1e-4);
    ([c[0] / m, c[1] / m, c[2] / m], m.min(12.0) * c[3])
}
/// Stück einer Leuchtspur, das der Kamera seine Breite zeigt. Breite, Stelle in der ganzen Spur und Farbe gelten für
/// Anfang und Ende
pub(super) fn streak(
    out: &mut Ribbon,
    eye: Vec3,
    (a, b): (Vec3, Vec3),
    wide: [f32; 2],
    part: [f32; 2],
    color: [[f32; 4]; 2],
) {
    let side = (b - a).cross(eye - a).normalize_or(Vec3::X) * 2.5;
    let (s, t) = (side * wide[0], side * wide[1]);
    let uv = [[part[0], -1.0], [part[1], -1.0], [part[1], 1.0], [part[0], 1.0]];
    out.quad(Kind::Bolt, Quad { at: [a - s, b - t, b + t, a + s], uv, seed: [0.0; 2], color });
}
/// Stück eines Bandes, das auf dem Boden liegt: Ecken links hinten, links vorn, rechts vorn, rechts hinten, dazu Meter
/// entlang und Farbe hinten und vorn
pub fn lane(out: &mut Vec<RibbonVert>, at: [Vec3; 4], along: [f32; 2], color: [[f32; 4]; 2]) {
    let mut r = Ribbon { verts: std::mem::take(out), ..Default::default() };
    let uv = [[along[0], -1.0], [along[1], -1.0], [along[1], 1.0], [along[0], 1.0]];
    r.quad(Kind::Lane, Quad { at, uv, seed: [0.0; 2], color });
    *out = r.verts;
}
/// Leuchtende Linie, die der Kamera immer ihre Breite zeigt. Für Anzeigen, nicht fürs Spiel.
pub fn beam(out: &mut Vec<RibbonVert>, eye: Vec3, (a, b): (Vec3, Vec3), wide: f32, color: [f32; 4]) {
    let side = (b - a).cross(eye - a).normalize_or(Vec3::X) * wide * 2.5;
    let mut r = Ribbon { verts: std::mem::take(out), ..Default::default() };
    r.quad(
        Kind::Bolt,
        Quad {
            at: [a - side, b - side, b + side, a + side],
            uv: [[0.0, -1.0], [1.0, -1.0], [1.0, 1.0], [0.0, 1.0]],
            seed: [0.0; 2],
            color: [color; 2],
        },
    );
    *out = r.verts;
}
