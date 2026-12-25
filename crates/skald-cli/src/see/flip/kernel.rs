// Part of FLIP, Copyright (c) 2020-2025, NVIDIA CORPORATION & AFFILIATES, see docs/licences/flip.txt
use rayon::prelude::*;
use std::f32::consts::PI;

/// Vier Kanäle, jeder mit eigenem Gewicht
pub type V = [f32; 4];

/// Erst waagrecht mit `x`, dann senkrecht mit `y` falten. Der Rand wiederholt sich.
pub fn conv(src: &[V], w: usize, x: &[V], y: &[V]) -> Vec<V> {
    let (h, r) = (src.len() / w, (x.len() / 2) as isize);
    let mut mid = vec![V::default(); src.len()];
    mid.par_chunks_exact_mut(w).zip(src.par_chunks_exact(w)).for_each(|(o, row)| {
        for (i, o) in o.iter_mut().enumerate() {
            for (k, g) in x.iter().enumerate() {
                let p = &row[(i as isize + k as isize - r).clamp(0, w as isize - 1) as usize];
                (0..4).for_each(|c| o[c] += g[c] * p[c]);
            }
        }
    });
    let mut out = vec![V::default(); src.len()];
    out.par_chunks_exact_mut(w).enumerate().for_each(|(j, o)| {
        for (k, g) in y.iter().enumerate() {
            let at = (j as isize + k as isize - r).clamp(0, h as isize - 1) as usize * w;
            for (o, p) in o.iter_mut().zip(&mid[at..at + w]) {
                (0..4).for_each(|c| o[c] += g[c] * p[c]);
            }
        }
    });
    out
}

/// Helligkeit, Rot-Grün und in zwei Teilen Blau-Gelb: So fein sieht das Auge jeden Kanal
pub fn eye(ppd: f32) -> Vec<V> {
    // Breite und bei Blau-Gelb Stärke der Glocken
    const B: V = [0.0047, 0.0053, 0.04, 0.025];
    const A: V = [1.0, 1.0, 34.1, 13.5];
    let r = (3.0 * (0.04 / (2.0 * PI * PI)).sqrt() * ppd).ceil() as i32;
    let bell = |i: i32, c: usize| {
        let (x, a) = (i as f32 / ppd, A[c] * (PI / B[c]).sqrt());
        (if c < 2 { a } else { a.sqrt() }) * (-PI * PI * x * x / B[c]).exp()
    };
    let mut k: Vec<V> = (-r..=r).map(|i| [0, 1, 2, 3].map(|c| bell(i, c))).collect();
    let mut sum = V::default();
    k.iter().for_each(|v| (0..4).for_each(|c| sum[c] += v[c]));
    let blue = sum[2].hypot(sum[3]);
    k.iter_mut().for_each(|v| *v = [v[0] / sum[0], v[1] / sum[1], v[2] / blue, v[3] / blue]);
    k
}

/// Waagrecht und senkrecht: Steigung und Krümmung in x, danach dasselbe in y
pub fn edges(ppd: f32) -> (Vec<V>, Vec<V>) {
    let s = 0.5 * 0.082 * ppd;
    let r = (3.0 * s).ceil() as i32;
    let mut k: Vec<[f32; 3]> = (-r..=r)
        .map(|i| {
            let x = i as f32;
            let g = (-x * x / (2.0 * s * s)).exp();
            [g, -x * g, (x * x / (s * s) - 1.0) * g]
        })
        .collect();
    // Glocke zählt zusammen 1, die Ableitungen auf jeder Seite der Null
    let sum = |c: usize, up: bool| k.iter().map(|v| v[c]).filter(|v| (*v > 0.0) == up).sum::<f32>().abs();
    let (all, d, dd) = (sum(0, true), [sum(1, false), sum(1, true)], [sum(2, false), sum(2, true)]);
    k.iter_mut().for_each(|v| {
        *v = [v[0] / all, v[1] / d[(v[1] > 0.0) as usize], v[2] / dd[(v[2] > 0.0) as usize]];
    });
    let across = k.iter().map(|[g, d, dd]| [*d, *dd, *g, *g]).collect();
    let down = k.iter().map(|[g, d, dd]| [*g, *g, *d, *dd]).collect();
    (across, down)
}
