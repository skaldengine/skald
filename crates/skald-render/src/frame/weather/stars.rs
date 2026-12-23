//! Sternenhimmel: die hellsten Sterne an ihrem wahren Platz, dazu Tausende gestreute nach echter Häufigkeit.
use super::super::{
    Ctx,
    pipes::{F16, overlay},
};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use skald_gpu::{Attach, Buffer, Cmd, Gpu, Pipe, Pipelines};

/// So viele gestreute Sterne kommen zu den bekannten dazu
const FAINT: usize = 9000;

pub struct Stars {
    pipe: Pipe,
    list: Option<(Buffer, u32)>,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Star {
    dir: [f32; 3],
    light: f32,
    color: [f32; 3],
    seed: f32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    s: u64,
    depth: u32,
    pad: u32,
}
impl Stars {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self { pipe: pl.add(overlay("stars", "stars.slang", ["stars_vs", "stars_fs"], F16)), list: None }
    }
    pub fn prepare(&mut self, gpu: &Gpu) -> Result<()> {
        if self.list.is_none() {
            let all = catalogue();
            self.list = Some((gpu.buffer_with("stars", &all)?, all.len() as u32));
        }
        Ok(())
    }
    pub fn record(&self, cmd: &Cmd, x: &Ctx) {
        let Some((b, n)) = &self.list else { return };
        cmd.render(&[Attach { img: &x.t.hdr[x.cur], clear: None }], None, |c| {
            c.bind(x.pl.get(self.pipe), &Push { f: x.f, s: b.addr, depth: x.t.depth[x.cur].tex, pad: 0 });
            c.draw(n * 6, 1);
        });
    }
}

/// Farbe zum Farbindex B−V: heiße Sterne blau, kühle orange. Etwas kräftiger als in Wirklichkeit
fn tint(bv: f32) -> [f32; 3] {
    let k = ((bv + 0.3) / 1.9).clamp(0.0, 1.0);
    let mix = |a: Vec3, b: Vec3, t: f32| a + (b - a) * t;
    let (blue, white, orange) = (Vec3::new(0.62, 0.76, 1.0), Vec3::new(1.0, 0.97, 0.92), Vec3::new(1.0, 0.66, 0.38));
    if k < 0.4 { mix(blue, white, k / 0.4) } else { mix(white, orange, (k - 0.4) / 0.6) }.into()
}
/// Helligkeit zur Größenklasse, gestaucht: Der Bildschirm zeigt keine sechs Größenklassen
fn light(mag: f32) -> f32 {
    10f32.powf(-0.4 * mag * 0.82) * 1.1
}
fn catalogue() -> Vec<Star> {
    let mut seed = 0x9e37_79b9u32;
    let mut rnd = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        (seed >> 8) as f32 / 16_777_216.0
    };
    let mut out: Vec<Star> = BRIGHT
        .iter()
        .map(|&(ra, dec, mag, bv)| {
            let (a, d) = ((ra * 15.0).to_radians(), dec.to_radians());
            let dir = [d.cos() * a.cos(), d.cos() * a.sin(), d.sin()];
            Star { dir, light: light(mag), color: tint(bv), seed: rnd() }
        })
        .collect();
    let pole = Vec3::new(-0.8676, -0.1981, 0.4560);
    while out.len() < BRIGHT.len() + FAINT {
        let (z, w) = (rnd() * 2.0 - 1.0, rnd() * std::f32::consts::TAU);
        let q = (1.0 - z * z).sqrt();
        let dir = Vec3::new(q * w.cos(), q * w.sin(), z);
        // Zur Milchstraße hin stehen sie dichter
        if rnd() > 0.28 + 0.72 * (-(dir.dot(pole) / 0.30).powi(2)).exp() {
            continue;
        }
        // Je Größenklasse gibt es etwa dreimal so viele
        let mag = (6.6 + (rnd().max(1e-5)).log10() / 0.51).max(2.9);
        let bv = -0.2 + 1.8 * rnd() * (0.4 + 0.6 * rnd());
        out.push(Star { dir: dir.into(), light: light(mag), color: tint(bv), seed: rnd() });
    }
    out
}

/// Rektaszension in Stunden, Deklination in Grad, Größenklasse, Farbindex
#[rustfmt::skip]
const BRIGHT: [(f32, f32, f32, f32); 120] = [
    // Großer Wagen, Polarstern, Kassiopeia, Kepheus
    (11.06, 61.75, 1.79, 1.07), (11.03, 56.38, 2.37, -0.02), (11.90, 53.69, 2.44, 0.00), (12.26, 57.03, 3.31, 0.08),
    (12.90, 55.96, 1.77, -0.02), (13.40, 54.93, 2.27, 0.02), (13.79, 49.31, 1.86, -0.19), (2.53, 89.26, 1.98, 0.60),
    (14.85, 74.16, 2.08, 1.47), (15.35, 71.83, 3.05, 0.05), (0.68, 56.54, 2.23, 1.17), (0.15, 59.15, 2.27, 0.34),
    (0.95, 60.72, 2.47, -0.15), (1.43, 60.24, 2.68, 0.13), (1.91, 63.67, 3.38, -0.15), (21.31, 62.59, 2.44, 0.22),
    // Orion, Großer und Kleiner Hund, Hase
    (5.92, 7.41, 0.50, 1.85), (5.24, -8.20, 0.13, -0.03), (5.42, 6.35, 1.64, -0.22), (5.53, -0.30, 2.23, -0.22),
    (5.60, -1.20, 1.70, -0.18), (5.68, -1.94, 1.77, -0.21), (5.80, -9.67, 2.09, -0.17), (5.59, -5.91, 2.77, -0.24),
    (5.59, -5.39, 4.00, -0.05), (5.59, 9.93, 3.33, -0.18), (6.75, -16.72, -1.46, 0.00), (6.38, -17.96, 1.98, -0.23),
    (7.14, -26.39, 1.84, 0.68), (6.98, -28.97, 1.50, -0.21), (7.40, -29.30, 2.45, -0.08), (7.66, 5.22, 0.34, 0.42),
    (7.45, 8.29, 2.90, -0.09), (5.55, -17.82, 2.58, 0.21),
    // Stier mit Plejaden, Fuhrmann, Zwillinge, Perseus
    (4.60, 16.51, 0.85, 1.54), (5.44, 28.61, 1.65, -0.13), (5.63, 21.14, 3.00, -0.19), (3.79, 24.11, 2.87, -0.09),
    (3.75, 24.11, 3.70, -0.11), (3.76, 24.37, 3.87, -0.07), (3.77, 23.95, 4.18, -0.06), (3.82, 24.05, 3.63, -0.09),
    (3.75, 24.47, 4.30, -0.11), (4.48, 15.87, 3.40, 0.18), (4.33, 15.63, 3.65, 0.99), (4.38, 17.54, 3.76, 0.98),
    (4.48, 19.18, 3.53, 1.01), (5.28, 46.00, 0.08, 0.80), (6.00, 44.95, 1.90, 0.03), (4.95, 33.17, 2.69, 1.53),
    (6.00, 37.21, 2.62, -0.08), (7.58, 31.89, 1.58, 0.03), (7.76, 28.03, 1.14, 1.00), (6.63, 16.40, 1.93, 0.00),
    (6.38, 22.51, 2.88, 1.64), (3.41, 49.86, 1.79, 0.48), (3.136, 40.96, 2.12, -0.05), (3.96, 40.01, 2.89, -0.18),
    // Löwe, Jungfrau, Bootes, Krone, Rabe
    (10.14, 11.97, 1.35, -0.11), (10.33, 19.84, 2.28, 1.15), (11.82, 14.57, 2.14, 0.09), (11.24, 20.52, 2.56, 0.12),
    (9.76, 23.77, 2.98, 0.80), (13.42, -11.16, 0.97, -0.23), (12.69, -1.45, 2.74, 0.36), (13.04, 10.96, 2.83, 0.94),
    (14.26, 19.18, -0.05, 1.23), (14.75, 27.07, 2.37, 0.97), (13.91, 18.40, 2.68, 0.58), (15.58, 26.71, 2.23, -0.02),
    (12.26, -17.54, 2.59, -0.11), (12.57, -23.40, 2.65, 0.89), (12.50, -16.52, 2.95, -0.05), (12.17, -22.62, 3.00, 1.33),
    // Sommerdreieck: Leier, Schwan, Adler, dazu Herkules
    (18.62, 38.78, 0.03, 0.00), (18.83, 33.36, 3.45, 0.00), (18.98, 32.69, 3.24, -0.05), (20.69, 45.28, 1.25, 0.09),
    (20.37, 40.26, 2.20, 0.68), (19.51, 27.96, 3.08, 1.13), (20.77, 33.97, 2.46, 1.03), (19.75, 45.13, 2.87, -0.03),
    (19.85, 8.87, 0.77, 0.22), (19.77, 10.61, 2.72, 1.52), (19.92, 6.41, 3.71, 0.86), (17.25, 14.39, 3.10, 1.44),
    (16.50, 21.49, 2.77, 0.94), (16.69, 31.60, 2.81, 0.65),
    // Skorpion, Schütze, Schlangenträger
    (16.49, -26.43, 0.96, 1.83), (16.01, -22.62, 2.32, -0.12), (16.09, -19.81, 2.62, -0.07), (15.98, -26.11, 2.89, -0.19),
    (16.84, -34.29, 2.29, 1.15), (17.62, -43.00, 1.87, 0.40), (17.56, -37.10, 1.63, -0.22), (18.40, -34.38, 1.85, -0.03),
    (18.92, -26.30, 2.02, -0.22), (19.04, -29.88, 2.59, 0.08), (18.35, -29.83, 2.70, 1.38), (18.47, -25.42, 2.81, 1.04),
    (17.58, 12.56, 2.07, 0.15), (17.17, -15.72, 2.43, 0.06),
    // Pegasus, Andromeda, Widder, Walfisch, Südlicher Fisch
    (23.08, 15.21, 2.49, -0.04), (23.06, 28.08, 2.42, 1.67), (0.22, 15.18, 2.83, -0.23), (0.14, 29.09, 2.06, -0.11),
    (21.74, 9.88, 2.39, 1.53), (1.16, 35.62, 2.05, 1.58), (2.06, 42.33, 2.26, 1.37), (2.12, 23.46, 2.00, 1.15),
    (0.73, -17.99, 2.02, 1.02), (22.96, -29.62, 1.16, 0.09),
    // Südhimmel: Canopus, Achernar, Kreuz und Zentaur
    (6.40, -52.70, -0.74, 0.15), (1.63, -57.24, 0.46, -0.16),
    (12.44, -63.10, 0.77, -0.24), (12.80, -59.69, 1.25, -0.23), (12.52, -57.11, 1.63, 1.59), (12.25, -58.75, 2.80, -0.23),
    (14.66, -60.83, -0.27, 0.71), (14.06, -60.37, 0.61, -0.23),
];
