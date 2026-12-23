//! Hören mit zwei Ohren: gemessene Filter eines Kunstkopfs, getrennt in Laufzeit und Klangfarbe.
//! Die Tabelle rechnet `art/hrtf.py` aus der SADIE-II-Datenbank (Apache-2.0, University of York).
use super::{TAPS, convolve, hermite};
use crate::BLOCK;
use glam::Vec3;
use std::sync::LazyLock;

static TABLE: &[u8] = include_bytes!("../../data/head.bin");
static HEAD: LazyLock<Head> = LazyLock::new(|| Head::parse(TABLE).expect("head.bin"));

pub struct Head {
    az: usize,
    el: usize,
    low: f32,
    /// Laufzeit zum linken Ohr in Abtastungen und sein Filter, je Richtung
    delay: Vec<f32>,
    filter: Vec<[f32; TAPS]>,
}
/// Filter und Laufzeiten für eine Richtung, links und rechts
#[derive(Clone, PartialEq)]
pub struct Ears {
    h: [[f32; TAPS]; 2],
    d: [f32; 2],
}
impl Head {
    pub fn get() -> &'static Head {
        &HEAD
    }
    fn parse(b: &[u8]) -> Option<Self> {
        let n = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]) as usize;
        let (az, el, taps, low) = (n(4), n(6), n(8), n(10));
        if &b[..4] != b"SKHR" || taps != TAPS {
            return None;
        }
        let f = |i: usize| f32::from_le_bytes(b[i..i + 4].try_into().unwrap());
        let (scale, k) = (f(12) / 32767.0, az * el);
        let (at, body) = (16, 16 + k * 4);
        let tap = |i: usize| i16::from_le_bytes([b[body + i * 2], b[body + i * 2 + 1]]) as f32 * scale;
        Some(Self {
            az,
            el,
            low: -(low as f32),
            delay: (0..k).map(|i| f(at + i * 4)).collect(),
            filter: (0..k).map(|i| std::array::from_fn(|t| tap(i * TAPS + t))).collect(),
        })
    }
    /// `dir` aus Sicht des Kopfes: x = rechts, y = oben, -z = vorn
    pub fn ears(&self, dir: Vec3) -> Ears {
        let d = dir.normalize_or(Vec3::NEG_Z);
        let (az, el) = ((-d.x).atan2(-d.z).to_degrees(), d.y.clamp(-1.0, 1.0).asin().to_degrees());
        let (l, r) = (self.one(az, el), self.one(-az, el));
        Ears { h: [l.0, r.0], d: [l.1, r.1] }
    }
    /// Ein Ohr, gemischt aus den vier nächsten Messungen
    fn one(&self, az: f32, el: f32) -> ([f32; TAPS], f32) {
        let a = az.rem_euclid(360.0) / 360.0 * self.az as f32;
        let e = ((el - self.low) / 15.0).clamp(0.0, self.el as f32 - 1.001);
        let (i, j, s, t) = (a as usize % self.az, e as usize, a.fract(), e.fract());
        let k = (i + 1) % self.az;
        let four = [(j, i, 1.0 - s, 1.0 - t), (j, k, s, 1.0 - t), (j + 1, i, 1.0 - s, t), (j + 1, k, s, t)];
        let (mut h, mut d) = ([0.0; TAPS], 0.0);
        for (row, col, u, v) in four {
            let n = row * self.az + col;
            d += self.delay[n] * u * v;
            h.iter_mut().zip(&self.filter[n]).for_each(|(h, f)| *h += f * u * v);
        }
        (h, d)
    }
}

/// Vorgeschichte: Filterlänge, längste Laufzeit und Rand
const PRE: usize = TAPS + 48;
/// So oft im Block wandert der Filter ein Stück weiter
const PART: usize = 64;

/// Eine Quelle auf dem Weg zu beiden Ohren
pub struct Binaural {
    line: [f32; PRE + BLOCK],
    now: Option<(Vec3, Ears)>,
}
impl Default for Binaural {
    fn default() -> Self {
        Self { line: [0.0; PRE + BLOCK], now: None }
    }
}
impl Binaural {
    /// Addiert `x` aus der Richtung `dir` auf beide Ohren
    pub fn run(&mut self, x: &[f32], dir: Vec3, out: [&mut [f32]; 2]) {
        let n = x.len();
        self.line[PRE..PRE + n].copy_from_slice(x);
        let old = self.now.take();
        // Unter einem halben Grad hört niemand einen Unterschied
        let same = old.as_ref().is_some_and(|(d, _)| d.dot(dir) > 0.99996);
        let now = if same { old.clone().unwrap() } else { (dir, Head::get().ears(dir)) };
        let from = old.map_or_else(|| now.1.clone(), |o| o.1);
        for (ear, out) in out.into_iter().enumerate() {
            let mut d = [0.0; TAPS - 1 + BLOCK];
            self.shifted(&mut d[..TAPS - 1 + n], from.d[ear], now.1.d[ear], n);
            if same {
                convolve(&now.1.h[ear], &d[..TAPS - 1 + n], out);
                continue;
            }
            let (a, b) = (&from.h[ear], &now.1.h[ear]);
            for i in (0..n).step_by(PART) {
                let end = (i + PART).min(n);
                let k = end as f32 / n as f32;
                let h = std::array::from_fn(|t| a[t] + (b[t] - a[t]) * k);
                convolve(&h, &d[i..end + TAPS - 1], &mut out[i..end]);
            }
        }
        self.now = Some(now);
        self.line.copy_within(n..n + PRE, 0);
    }
    /// Verspätete Fassung für ein Ohr, die Verspätung wandert im Block von `a` nach `b`
    fn shifted(&self, d: &mut [f32], a: f32, b: f32, n: usize) {
        let step = (b - a) / n as f32;
        for (i, y) in d.iter_mut().enumerate() {
            let k = (i + 1).saturating_sub(TAPS - 1) as f32;
            // Zwei Abtastungen Vorrat, denn die Kurve durch vier Punkte braucht auch die danach
            let at = (PRE + i - 1 - TAPS) as f32 - (a + step * k);
            let (j, t) = (at as usize, at.fract());
            let p = |o: usize| self.line.get(j + o - 1).copied().unwrap_or(0.0);
            *y = if t < 1e-4 { p(1) } else { hermite([p(0), p(1), p(2), p(3)], t) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::Noise;
    fn heard(dir: Vec3) -> [f32; 2] {
        let (mut b, mut r, mut e) = (Binaural::default(), Noise::new(3), [0.0; 2]);
        for _ in 0..40 {
            let x: Vec<f32> = (0..200).map(|_| r.white()).collect();
            let (mut l, mut q) = (vec![0.0; 200], vec![0.0; 200]);
            b.run(&x, dir, [&mut l, &mut q]);
            e[0] += l.iter().map(|x| x * x).sum::<f32>();
            e[1] += q.iter().map(|x| x * x).sum::<f32>();
        }
        e
    }
    #[test]
    fn the_near_ear_hears_more() {
        let [l, r] = heard(Vec3::X);
        assert!(r > l * 8.0, "{l} {r}");
        let [l, r] = heard(Vec3::NEG_X);
        assert!(l > r * 8.0);
        let [l, r] = heard(Vec3::NEG_Z);
        assert!((l / r - 1.0).abs() < 1e-3);
    }
    #[test]
    fn the_far_ear_hears_later() {
        let e = Head::get().ears(Vec3::X);
        assert!(e.d[0] - e.d[1] > 25.0 && e.d[0] < 40.0, "{:?}", e.d);
    }
    #[test]
    fn turning_makes_no_clicks() {
        let mut b = Binaural::default();
        let (mut last, mut worst) = (0.0f32, 0.0f32);
        for k in 0..200 {
            let x: Vec<f32> = (0..256).map(|i| ((k * 256 + i) as f32 * 0.02).sin()).collect();
            let a = k as f32 * 0.05;
            let (mut l, mut r) = (vec![0.0; 256], vec![0.0; 256]);
            b.run(&x, Vec3::new(a.sin(), 0.0, -a.cos()), [&mut l, &mut r]);
            for y in l {
                worst = worst.max((y - last).abs());
                last = y;
            }
        }
        // Der Ton selbst ändert sich je Schritt um höchstens 0,02 mal seine Lautstärke
        assert!(worst < 0.05, "{worst}");
    }
}
