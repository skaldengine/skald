//! FLIP: Wie deutlich sieht ein Mensch den Unterschied, wenn er zwischen zwei Bildern hin und her schaltet?
//! 0 = gar nicht, 1 = größtmöglich. Übertragen aus <https://github.com/NVlabs/flip> (Andersson et al., 2020).
//!
//! Copyright (c) 2020-2025, NVIDIA CORPORATION & AFFILIATES. All rights reserved.
//!
//! Redistribution and use in source and binary forms, with or without modification, are permitted provided that the
//! following conditions are met:
//!
//! 1. Redistributions of source code must retain the above copyright notice, this list of conditions and the following
//!    disclaimer.
//! 2. Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the
//!    following disclaimer in the documentation and/or other materials provided with the distribution.
//! 3. Neither the name of the copyright holder nor the names of its contributors may be used to endorse or promote
//!    products derived from this software without specific prior written permission.
//!
//! THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES,
//! INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
//! DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
//! SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
//! SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY,
//! WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
//! OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
pub mod color;
mod kernel;

use crate::engine::Img;
use color::{C, hunt, hyab, lab, linear, rgb, ycxcz};
use kernel::{V, conv};
use rayon::prelude::*;
use std::f32::consts::PI;

/// Bildpunkte je Grad Blickwinkel: 4K-Schirm, 70 cm breit, aus 70 cm Entfernung
const PPD: f32 = 3840.0 * PI / 180.0;
const QC: f32 = 0.7;
const PC: f32 = 0.4;
const PT: f32 = 0.95;
const QF: f32 = 0.5;

/// Unterschied je Bildpunkt, 0 bis 1
pub struct Flip {
    pub w: usize,
    pub h: usize,
    pub map: Vec<f32>,
}

/// Beide Bilder müssen gleich groß sein.
pub fn flip(a: &Img, b: &Img) -> Flip {
    let (w, h) = (a.w as usize, a.h as usize);
    let table: Vec<f32> = (0..256).map(|i| linear(i as f32 / 255.0)).collect();
    let load = |i: &Img| -> Vec<C> {
        i.px.par_chunks_exact(4).map(|p| ycxcz([0, 1, 2].map(|k| table[p[k] as usize]))).collect()
    };
    let (a, b) = (load(a), load(b));
    let (color, feature) = (colors(&a, &b, w), features(&a, &b, w));
    let map = color.par_iter().zip(&feature).map(|(c, f)| c.powf(1.0 - f)).collect();
    Flip { w, h, map }
}

/// Farbunterschied nach dem, was das Auge aus dieser Entfernung noch auflöst
fn colors(a: &[C], b: &[C], w: usize) -> Vec<f32> {
    let k = kernel::eye(PPD);
    let seen = |v: &[C]| -> Vec<C> {
        let v: Vec<V> = v.iter().map(|c| [c[0], c[1], c[2], c[2]]).collect();
        let v = conv(&v, w, &k, &k);
        v.par_iter().map(|c| hunt(lab(rgb([c[0], c[1], c[2] + c[3]])))).collect()
    };
    let (a, b) = (seen(a), seen(b));
    let of = |c: C| hunt(lab(c));
    let most = hyab(of([0.0, 1.0, 0.0]), of([0.0, 0.0, 1.0])).powf(QC);
    let knee = PC * most;
    let one = |(a, b): (&C, &C)| {
        let d = hyab(*a, *b).powf(QC);
        if d < knee { d * PT / knee } else { PT + (d - knee) / (most - knee) * (1.0 - PT) }
    };
    a.par_iter().zip(&b).map(one).collect()
}

/// Unterschied an Kanten und Punkten, die besonders auffallen
fn features(a: &[C], b: &[C], w: usize) -> Vec<f32> {
    let (across, down) = kernel::edges(PPD);
    let find = |v: &[C]| -> Vec<[f32; 2]> {
        let v: Vec<V> = v.iter().map(|c| [(c[0] + 16.0) / 116.0; 4]).collect();
        let v = conv(&v, w, &across, &down);
        v.par_iter().map(|c| [c[0].hypot(c[2]), c[1].hypot(c[3])]).collect()
    };
    let (a, b) = (find(a), find(b));
    let one = |(a, b): (&[f32; 2], &[f32; 2])| {
        let most = (a[0] - b[0]).abs().max((a[1] - b[1]).abs());
        (most * std::f32::consts::FRAC_1_SQRT_2).powf(QF)
    };
    a.par_iter().zip(&b).map(one).collect()
}

impl Flip {
    /// Mittel über das ganze Bild: die Zahl, die man vergleicht
    pub fn mean(&self) -> f32 {
        (self.map.iter().map(|v| *v as f64).sum::<f64>() / self.map.len().max(1) as f64) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn plain(c: [u8; 3]) -> Img {
        Img { w: 64, h: 48, px: [c[0], c[1], c[2], 255].repeat(64 * 48) }
    }
    #[test]
    fn same_picture_is_zero_and_black_to_white_is_large() {
        let (a, b) = (plain([40, 90, 200]), plain([0; 3]));
        assert_eq!(flip(&a, &a).mean(), 0.0);
        assert!(flip(&b, &plain([255; 3])).mean() > 0.9);
        assert!(flip(&a, &plain([41, 90, 200])).mean() < 0.05);
    }
    #[test]
    fn an_edge_counts_only_where_it_is() {
        let (a, mut b) = (plain([90; 3]), plain([90; 3]));
        (0..48).for_each(|y| b.px[(y * 64 + 10) * 4..][..3].fill(250));
        let f = flip(&a, &b);
        assert!(f.map[24 * 64 + 10] > 0.3 && f.map[24 * 64 + 50] < 1e-3);
    }
    /// Bilder und Sollwert aus dem Repository von FLIP: `SKALD_FLIP=<Ordner mit reference.png und test.png>`
    #[test]
    fn matches_the_reference() {
        let Ok(d) = std::env::var("SKALD_FLIP") else { return };
        let i = |n: &str| Img::load(&std::path::Path::new(&d).join(n)).unwrap();
        let m = flip(&i("reference.png"), &i("test.png")).mean();
        assert!((m - 0.159_693).abs() < 1e-4, "{m}");
    }
}
