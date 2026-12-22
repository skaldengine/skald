//! Leuchtende Bänder aus Dreiecken und das Licht, das sie werfen.
use glam::Vec3;
use skald_render::RibbonVert;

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
}
#[derive(Default)]
pub(super) struct Ribbon {
    pub verts: Vec<RibbonVert>,
}
/// Viereck. Ecken 0 und 3 liegen am Anfang des Bandes, 1 und 2 am Ende, `seed` und `color` gelten für Anfang und Ende.
pub(super) struct Quad {
    pub at: [Vec3; 4],
    pub uv: [[f32; 2]; 4],
    pub seed: [f32; 2],
    pub color: [[f32; 4]; 2],
}
impl Ribbon {
    pub fn quad(&mut self, kind: Kind, q: Quad) {
        for k in [0, 1, 2, 0, 2, 3] {
            let end = usize::from(k == 1 || k == 2);
            self.verts.push(RibbonVert {
                pos: q.at[k].into(),
                kind: kind as u32 as f32,
                color: q.color[end],
                uv: q.uv[k],
                seed: q.seed[end],
                pad: 0.0,
            });
        }
    }
}
/// Farbe auf 1 gebracht, dazu ihre Stärke
pub(super) fn hue(c: [f32; 4]) -> ([f32; 3], f32) {
    let m = c[0].max(c[1]).max(c[2]).max(1e-4);
    ([c[0] / m, c[1] / m, c[2] / m], m.min(12.0) * c[3])
}
