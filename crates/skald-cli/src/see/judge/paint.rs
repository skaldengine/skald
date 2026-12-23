//! Den Unterschied zweier Bilder als Karte malen.
use crate::{engine::Img, see::flip::Flip};
use rayon::prelude::*;

/// Dunkles Graubild des alten Standes, darauf leuchtet der Unterschied von Violett über Orange bis Hellgelb
pub fn map(a: &Img, f: &Flip) -> Img {
    let one = |(p, v): (&[u8], &f32)| {
        let g = (p[0] as f32 * 0.3 + p[1] as f32 * 0.6 + p[2] as f32 * 0.1) * 0.35;
        // Schwaches bleibt dunkel, damit das Auge zuerst die starken Stellen findet
        let k = ((v - 0.04) / 0.10).clamp(0.0, 1.0);
        let c = glow((v * 1.6).min(1.0));
        let [r, y, b] = c.map(|c| (g * (1.0 - k) + (c * 255.0 + g * 0.3) * k).min(255.0) as u8);
        [r, y, b, 255]
    };
    Img { w: a.w, h: a.h, px: a.px.par_chunks_exact(4).zip(&f.map).flat_map_iter(one).collect() }
}
/// Farbverlauf „magma“ von 0 bis 1, als Polynom genähert
fn glow(t: f32) -> [f32; 3] {
    const K: [[f32; 3]; 7] = [
        [-0.002_136, -0.000_750, -0.005_386],
        [0.251_661, 0.677_523, 2.494_027],
        [8.353_717, -3.577_720, 0.314_468],
        [-27.668_733, 14.264_731, -13.649_213],
        [52.176_140, -27.943_606, 12.944_169],
        [-50.768_525, 29.046_583, 4.234_153],
        [18.655_705, -11.489_774, -5.601_962],
    ];
    [0, 1, 2].map(|c| K.iter().rev().fold(0.0, |s, k| s * t + k[c]).clamp(0.0, 1.0))
}
