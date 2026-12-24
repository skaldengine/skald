//! Was der Wind aus dem Meer macht: Spektrum JONSWAP mit der Streuung nach Donelan und Banner, zerlegt in die Wellen
//! zweier Felder. Das geschieht nur hier. Spiel und Karte bekommen dieselbe Liste und drehen nur noch Phasen weiter,
//! deshalb liegt ein Boot auf der Welle, die man sieht.
use bytemuck::{Pod, Zeroable};
use glam::Vec2;
use rayon::prelude::*;
use std::{
    f32::consts::{PI, TAU},
    sync::Arc,
};

const G: f32 = 9.81;
/// Kanten der beiden Felder in Metern. Kein Vielfaches voneinander, damit sich nichts sichtbar wiederholt
pub const SEA_EDGE: [f32; 2] = [1187.0, 211.0];
/// Längere Wellen gehören ins erste Feld, kürzere ins zweite
const SPLIT: f32 = 60.0;
/// Wellenzahlen je Kante eines Felds, von −48 bis 47. Feinere passen nicht auf das Raster des Spiels
pub const BINS: usize = 96;
/// Nach so vielen Sekunden beginnt das Meer von vorn. Jede Welle macht in dieser Zeit ganze Umläufe
pub const ROUND: f64 = 1024.0;
/// Neigung, die die beiden feinsten Felder aus `spectrum.rs` mit den Stärken im Shader zusammen haben, im Quadrat
const FINE: f32 = 0.0128;
/// Darüber wächst kein Meer mehr, m/s
pub const GALE: f32 = 32.0;

/// Eine Welle. Gegenstück: `OceanBin` in shaders/water_ocean.slang
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default, PartialEq)]
pub struct Bin {
    /// Stärke und Phase als komplexe Zahl
    pub wave: [f32; 2],
    /// Umläufe in `ROUND` Sekunden, eine ganze Zahl
    pub turns: f32,
}

/// Ein Meer zu einem Wind
#[derive(Clone, Debug)]
pub struct Start {
    /// Beide Felder hintereinander, zeilenweise entlang z
    pub bins: Arc<Vec<Bin>>,
    /// Kennzeichnende Wellenhöhe in Metern
    pub height: f32,
    /// Länge der stärksten Wellen in Metern
    pub length: f32,
    /// Mittlere Kreisfrequenz
    pub beat: f32,
    /// Neigung aller Wellen im Quadrat, auch derer, die kein Feld zeigt
    pub rough: f32,
    /// Stärke der feinen Wellen, die nur das Bild kennt
    pub ripple: f32,
    /// Anteil der Fläche unter Schaum
    pub cover: f32,
    /// Ab dieser Stauchung bricht ein Kamm
    pub limit: f32,
    /// Anteil des zweiten Felds daran. Nur daraus entsteht im Bild der Schaum
    pub short: f32,
}

/// Wie die Wellen über die Frequenzen verteilt sind
struct Spectrum {
    alpha: f32,
    peak: f32,
    gamma: f32,
}
impl Spectrum {
    /// `fetch`: So viele Meter weit hatte der Wind Anlauf
    fn new(speed: f32, fetch: f32) -> Self {
        let grown = 0.855 * G / speed;
        let peak = grown.max(22.0 * (G * G / (speed * fetch)).cbrt());
        let alpha = (0.076 * (speed * speed / (fetch * G)).powf(0.22)).max(0.0081);
        // Junge See hat einen spitzen Gipfel, ausgereifte einen breiten
        let gamma = 1.0 + 2.3 * ((peak / grown - 1.0) / 0.4).clamp(0.0, 1.0);
        Self { alpha, peak, gamma }
    }
    /// Varianz der Höhe je Kreisfrequenz
    fn power(&self, w: f32) -> f32 {
        let sigma = if w <= self.peak { 0.07 } else { 0.09 };
        let bump = self.gamma.powf((-(w / self.peak - 1.0).powi(2) / (2.0 * sigma * sigma)).exp());
        self.alpha * G * G / w.powi(5) * (-1.25 * (self.peak / w).powi(4)).exp() * bump
    }
    /// Anteil je Winkel. Die stärksten Wellen laufen am ehesten mit dem Wind, kurze und lange streuen weiter
    fn spread(&self, w: f32, side: f32) -> f32 {
        let r = w / self.peak;
        let b = if r < 0.95 {
            2.61 * r.max(0.56).powf(1.3)
        } else if r < 1.6 {
            2.28 * r.powf(-1.3)
        } else {
            10f32.powf(-0.4 + 0.8393 * (-0.567 * (r * r).ln()).exp())
        };
        b / (2.0 * (b * PI).tanh()) / (b * side).cosh().powi(2)
    }
}

impl Start {
    /// `dir`: wohin der Wind weht, Länge 1. `sharp`: wie weit die Kämme zusammenlaufen
    pub fn new(speed: f32, dir: Vec2, fetch: f32, sharp: f32) -> Self {
        let speed = speed.clamp(0.5, GALE);
        let s = Spectrum::new(speed, fetch.max(1000.0));
        let n = BINS * BINS;
        let bins: Vec<Bin> =
            (0..n * 2).into_par_iter().with_min_len(BINS * 6).map(|i| bin(&s, dir, i / n, i)).collect();
        let (mut power, mut steep, mut long, mut beat) = (0.0, 0.0, 0.0, 0.0);
        for (i, b) in bins.iter().enumerate() {
            let e = 2.0 * (b.wave[0] * b.wave[0] + b.wave[1] * b.wave[1]);
            power += e;
            let s = e * wave(i / n, i % n).length_squared();
            steep += s;
            long += if i < n { s } else { 0.0 };
            beat += e * b.turns;
        }
        // Neigung des wirklichen Meeres nach Cox und Munk, Schaum nach Monahan
        let rough = (0.003 + 0.00512 * speed).max(steep);
        let cover = (3.84e-6 * speed.powf(3.41)).min(0.3);
        Self {
            bins: Arc::new(bins),
            height: 4.0 * power.sqrt(),
            length: TAU * G / (s.peak * s.peak),
            beat: beat / power.max(1e-12) * TAU / ROUND as f32,
            rough,
            ripple: ((rough - steep) / FINE).sqrt().min(2.2),
            cover,
            // Nur ein kleiner Teil des Schaums entsteht gerade, der Rest liegt noch vom letzten Kamm
            limit: (rare(0.12 * cover) * sharp * steep.sqrt()).max(1e-4),
            short: ((steep - long).max(0.0) / steep.max(1e-12)).sqrt(),
        }
    }
}

/// Wellenvektor des Eintrags `at` in Feld `c`
fn wave(c: usize, at: usize) -> Vec2 {
    let half = (BINS / 2) as f32;
    Vec2::new((at % BINS) as f32 - half, (at / BINS) as f32 - half) * (TAU / SEA_EDGE[c])
}
fn bin(s: &Spectrum, dir: Vec2, c: usize, i: usize) -> Bin {
    let (k, dk) = (wave(c, i % (BINS * BINS)), TAU / SEA_EDGE[c]);
    let len = k.length();
    let (lo, hi) = if c == 0 { (dk * 0.5, TAU / SPLIT) } else { (TAU / SPLIT, dk * (BINS / 2) as f32 - dk * 0.5) };
    let w = (G * len).sqrt();
    let turns = (w as f64 * ROUND / std::f64::consts::TAU).round() as f32;
    if len < lo || len >= hi {
        return Bin { wave: [0.0; 2], turns };
    }
    // Von der Frequenz zur Fläche der Wellenvektoren: tiefes Wasser, Gruppen laufen halb so schnell
    let density = s.power(w) * G / (2.0 * w) / len * s.spread(w, dir.perp_dot(k).atan2(dir.dot(k)));
    let (luck, phase) = dice(i as u32);
    let amp = (density * dk * dk * 0.5 * (0.4 + 1.2 * luck)).sqrt();
    let (sin, cos) = (phase * TAU).sin_cos();
    Bin { wave: [amp * cos, amp * sin], turns }
}
/// Zwei Zufallszahlen, die nur an der Nummer einer Welle hängen: Dreht der Wind, wächst und schrumpft jede für sich,
/// aber keine springt
fn dice(n: u32) -> (f32, f32) {
    let mix = |v: u32| {
        let v = (v ^ (v >> 16)).wrapping_mul(0x7feb_352d);
        let v = (v ^ (v >> 15)).wrapping_mul(0x846c_a68b);
        ((v ^ (v >> 16)) >> 8) as f32 / 16_777_216.0
    };
    (mix(n * 2 + 0x51f0), mix(n * 2 + 0x51f1))
}
/// So viele mittlere Abweichungen weit draußen liegt der Anteil `p` einer Normalverteilung
fn rare(p: f32) -> f32 {
    let t = (-2.0 * p.clamp(1e-9, 0.4).ln()).sqrt();
    t - (2.515517 + t * (0.802853 + t * 0.010328)) / (1.0 + t * (1.432788 + t * (0.189269 + t * 0.001308)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn more_wind_makes_higher_and_longer_waves() {
        let of = |u: f32| Start::new(u, Vec2::X, 200_000.0, 0.85);
        let all = [3.0, 6.0, 10.0, 15.0, 22.0].map(of);
        for w in all.windows(2) {
            assert!(w[1].height > w[0].height * 1.3 && w[1].length > w[0].length && w[1].cover > w[0].cover);
            assert!(w[1].limit < w[0].limit * 3.0 && w[1].limit > 0.0, "{} {}", w[0].limit, w[1].limit);
        }
        // Je stärker der Wind, desto mehr der Steilheit steckt in den langen Wellen
        assert!(all[0].short > 0.95 && all[4].short < all[2].short && all[4].short > 0.4, "{}", all[4].short);
        // Ausgereifte See bei 10 m/s: gut zwei Meter, um hundert Meter lang
        assert!((1.6..2.8).contains(&all[2].height), "{}", all[2].height);
        assert!((70.0..130.0).contains(&all[2].length), "{}", all[2].length);
        assert!(Start::new(0.0, Vec2::X, 1.0, 0.85).height < 0.02);
    }
    #[test]
    fn a_short_run_keeps_the_sea_low() {
        let (bay, ocean) = (Start::new(12.0, Vec2::X, 5_000.0, 0.85), Start::new(12.0, Vec2::X, 500_000.0, 0.85));
        assert!(bay.height < ocean.height * 0.5 && bay.length < ocean.length * 0.6, "{} {}", bay.height, ocean.height);
    }
    #[test]
    fn waves_run_with_the_wind() {
        let s = Start::new(12.0, Vec2::Y, 200_000.0, 0.85);
        let n = BINS * BINS;
        let (mut with, mut against) = (0.0, 0.0);
        for (i, b) in s.bins.iter().enumerate() {
            let e = b.wave[0].powi(2) + b.wave[1].powi(2);
            *(if wave(i / n, i % n).y > 0.0 { &mut with } else { &mut against }) += e;
        }
        assert!(with > against * 10.0, "{with} {against}");
        assert!((rare(0.05) - 1.645).abs() < 0.01 && (rare(0.001) - 3.09).abs() < 0.01);
    }
}
