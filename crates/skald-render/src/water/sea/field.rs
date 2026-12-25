//! Dieselben Wellen wie auf der Karte, vom Prozessor gerechnet: zwei Felder von 128 × 128 Stellen, zwischen denen eine
//! glatte Kurve läuft. Die Karte rechnet 256 × 256 aus derselben Liste, beide zeigen dieselbe Fläche.
use super::wind::{BINS, Bin, ROUND, SEA_EDGE};
use glam::{Vec2, Vec3};
use rayon::prelude::*;
use std::f32::consts::{PI, TAU};

const N: usize = 128;
/// So oft wird das Teilchen gesucht, das gerade über einem Ort liegt
const SEARCH: usize = 5;

/// Zwei wirkliche Felder, die zusammen als eine komplexe Zahl durch die Rechnung gehen
#[derive(Clone)]
struct Pair(Vec<f32>, Vec<f32>);
#[derive(Clone)]
struct Layer {
    edge: f32,
    /// Verschiebung in x und z
    side: Pair,
    /// Höhe und wie schnell sie sich ändert
    rise: Pair,
    /// Geschwindigkeit in x und z
    run: Pair,
}
#[derive(Clone)]
pub struct Field([Layer; 2]);

impl Default for Field {
    fn default() -> Self {
        let pair = || Pair(vec![0.0; N * N], vec![0.0; N * N]);
        Self(SEA_EDGE.map(|edge| Layer { edge, side: pair(), rise: pair(), run: pair() }))
    }
}
impl Field {
    /// `turn`: Stelle im Umlauf von `ROUND` Sekunden, 0 bis 1
    pub fn fill(&mut self, bins: &[Bin], turn: f32, sharp: f32) {
        self.0[..].par_iter_mut().zip(bins.par_chunks(BINS * BINS)).for_each(|(l, b)| l.fill(b, turn, sharp));
    }
    /// Verschiebung eines Teilchens, das in Ruhe bei `p` liegt
    pub fn offset(&self, p: Vec2) -> Vec3 {
        self.0.iter().fold(Vec3::ZERO, |o, l| o + Vec3::from(l.read([&l.side.0, &l.rise.0, &l.side.1], p)))
    }
    pub fn most(&self) -> f32 {
        const PEAK: f32 = 1.25 * 1.25;
        self.0.iter().map(|l| l.rise.0.iter().fold(0.0f32, |m, y| m.max(y.abs()))).sum::<f32>() * PEAK
    }
    /// Seine Geschwindigkeit
    pub fn speed(&self, p: Vec2) -> Vec3 {
        self.0.iter().fold(Vec3::ZERO, |o, l| o + Vec3::from(l.read([&l.run.0, &l.rise.1, &l.run.1], p)))
    }
    /// Höhe über dem Ort `p`, Bewegung des Wassers dort und die Richtung nach oben. `calm`: wie viel von den Wellen
    /// über dem Grund einer Stelle übrig ist
    pub fn at(&self, p: Vec2, calm: impl Fn(Vec2) -> f32) -> (f32, Vec3, Vec3) {
        let (mut q, mut k) = (p, calm(p));
        for i in 0..SEARCH {
            let o = self.offset(q) * k;
            q = p - Vec2::new(o.x, o.z);
            if i == 1 {
                k = calm(q);
            }
        }
        const E: f32 = 0.5;
        let o = self.offset(q);
        let (a, b) = (self.offset(q + Vec2::X * E) - o, self.offset(q + Vec2::Y * E) - o);
        let up = (b * k + Vec3::Z * E).cross(a * k + Vec3::X * E).normalize_or(Vec3::Y);
        (o.y * k, self.speed(q) * k, up)
    }
    /// Höhe und waagrechte Geschwindigkeit an einer ruhenden Stelle, grob. Für viele Zellen auf einmal
    pub fn quick(&self, p: Vec2) -> (f32, Vec2) {
        let mut o = Vec3::ZERO;
        for l in &self.0 {
            o += Vec3::from(l.near([&l.rise.0, &l.run.0, &l.run.1], p));
        }
        (o.x, Vec2::new(o.y, o.z))
    }
    /// Wie sehr sich die Fläche hier staucht: hohe Werte heißen, dass ein Kamm bricht
    pub fn squeeze(&self, p: Vec2) -> f32 {
        let one = |l: &Layer| {
            let cell = l.edge / N as f32;
            let side = |x: f32, z: f32| Vec2::from(l.near([&l.side.0, &l.side.1], p + Vec2::new(x, z) * cell));
            (side(-1.0, 0.0).x - side(1.0, 0.0).x + side(0.0, -1.0).y - side(0.0, 1.0).y) / (2.0 * cell)
        };
        self.0.iter().map(one).sum()
    }
}

/// Gewichte einer Kurve, die durch die Stützstellen läuft
fn weights(f: f32) -> [f32; 4] {
    let (f2, f3) = (f * f, f * f * f);
    [2.0 * f2 - f3 - f, 3.0 * f3 - 5.0 * f2 + 2.0, 4.0 * f2 - 3.0 * f3 + f, f3 - f2].map(|v| v * 0.5)
}
#[inline]
fn wrap(v: i32) -> usize {
    v.rem_euclid(N as i32) as usize
}
impl Layer {
    /// Werte mehrerer Felder zwischen 16 Stellen
    fn read<const K: usize>(&self, of: [&[f32]; K], p: Vec2) -> [f32; K] {
        let u = p * (N as f32 / self.edge);
        let c = u.floor();
        let (x, z) = (c.x as i32, c.y as i32);
        let (wx, wz) = (weights(u.x - c.x), weights(u.y - c.y));
        let mut out = [0.0; K];
        for (i, wx) in wx.iter().enumerate() {
            let row = wrap(x + i as i32 - 1) * N;
            for (j, wz) in wz.iter().enumerate() {
                let k = row + wrap(z + j as i32 - 1);
                out.iter_mut().zip(&of).for_each(|(o, f)| *o += f[k] * wx * wz);
            }
        }
        out
    }
    /// Dasselbe zwischen vier Stellen
    fn near<const K: usize>(&self, of: [&[f32]; K], p: Vec2) -> [f32; K] {
        let u = p * (N as f32 / self.edge);
        let c = u.floor();
        let (f, x, z) = (u - c, c.x as i32, c.y as i32);
        let (a, b) = (wrap(x) * N, wrap(x + 1) * N);
        let (i, j) = (wrap(z), wrap(z + 1));
        of.map(|v| {
            let (l, r) = (v[a + i] + (v[a + j] - v[a + i]) * f.y, v[b + i] + (v[b + j] - v[b + i]) * f.y);
            l + (r - l) * f.x
        })
    }
    fn fill(&mut self, bins: &[Bin], turn: f32, sharp: f32) {
        let half = (BINS / 2) as f32;
        let (dk, beat) = (TAU / self.edge, TAU / ROUND as f32);
        let all = [&mut self.side, &mut self.rise, &mut self.run];
        for v in all.into_iter().flat_map(|p| [&mut p.0, &mut p.1]) {
            v.fill(0.0);
        }
        for j in 1..BINS {
            for i in 1..BINS {
                let (p, q) = (&bins[j * BINS + i], &bins[(BINS - j) * BINS + BINS - i]);
                if p.wave == [0.0; 2] && q.wave == [0.0; 2] {
                    continue;
                }
                let k = Vec2::new(i as f32 - half, j as f32 - half) * dk;
                let u = k / k.length();
                let (s, c) = ((p.turns * turn).fract() * TAU).sin_cos();
                // Die Welle, die entlang k läuft, und das Spiegelbild der entgegengesetzten: So bleibt alles reell
                let a = [p.wave[0] * c + p.wave[1] * s, p.wave[1] * c - p.wave[0] * s];
                let b = [q.wave[0] * c + q.wave[1] * s, q.wave[0] * s - q.wave[1] * c];
                let h = [a[0] + b[0], a[1] + b[1]];
                let w = p.turns * beat;
                let v = [(a[1] - b[1]) * w, (b[0] - a[0]) * w];
                let at = (j + N - BINS / 2) % N * N + (i + N - BINS / 2) % N;
                // Zur Seite geht alles eine Viertelwelle später: die Kämme laufen zusammen
                let turned = |h: [f32; 2], k: f32| [-h[1] * u.x * k - h[0] * u.y * k, h[0] * u.x * k - h[1] * u.y * k];
                let (side, run) = (turned(h, sharp), turned(v, 1.0));
                (self.side.0[at], self.side.1[at]) = (side[0], side[1]);
                (self.run.0[at], self.run.1[at]) = (run[0], run[1]);
                (self.rise.0[at], self.rise.1[at]) = (h[0] - v[1], h[1] + v[0]);
            }
        }
        [&mut self.side, &mut self.rise, &mut self.run].into_par_iter().for_each(Pair::back);
    }
}
impl Pair {
    /// Aus dem Frequenzraum zurück. Danach stehen die Werte spaltenweise: erst x, dann z
    fn back(&mut self) {
        self.columns();
        for v in [&mut self.0, &mut self.1] {
            for j in 1..N {
                for i in 0..j {
                    v.swap(j * N + i, i * N + j);
                }
            }
        }
        self.columns();
    }
    /// Jede Spalte zurückverwandeln. Jede Stufe verknüpft ganze Zeilen, so rechnet der Prozessor viele auf einmal
    fn columns(&mut self) {
        let Self(re, im) = self;
        for j in 0..N {
            let r = j.reverse_bits() >> (usize::BITS - N.trailing_zeros());
            if r > j {
                for v in [&mut *re, &mut *im] {
                    let (a, b) = v.split_at_mut(r * N);
                    a[j * N..(j + 1) * N].swap_with_slice(&mut b[..N]);
                }
            }
        }
        let mut s = 1;
        while s < N {
            for j in 0..s {
                let (sin, cos) = (PI * j as f32 / s as f32).sin_cos();
                for a in (j..N).step_by(2 * s) {
                    let ((ar, br), (ai, bi)) = (rows(re, a, a + s), rows(im, a, a + s));
                    for (((ar, ai), br), bi) in ar.iter_mut().zip(ai).zip(br).zip(bi) {
                        let (x, y) = (*br * cos - *bi * sin, *br * sin + *bi * cos);
                        (*br, *bi) = (*ar - x, *ai - y);
                        (*ar, *ai) = (*ar + x, *ai + y);
                    }
                }
            }
            s *= 2;
        }
    }
}
/// Die Zeilen `a` und `b`, `a` liegt davor
fn rows(v: &mut [f32], a: usize, b: usize) -> (&mut [f32], &mut [f32]) {
    let (x, y) = v.split_at_mut(b * N);
    (&mut x[a * N..(a + 1) * N], &mut y[..N])
}

#[cfg(test)]
mod tests {
    use super::{super::Start, *};

    fn sea() -> (Start, Field) {
        let s = Start::new(12.0, Vec2::from_angle(0.7), 200_000.0, 0.85);
        let mut f = Field::default();
        f.fill(&s.bins, 0.37, 0.85);
        (s, f)
    }
    /// Verschiebung aus der Definition: Welle für Welle zusammengezählt, ohne schnelle Rückrechnung
    fn slow(s: &Start, turn: f32, p: Vec2) -> Vec3 {
        let mut o = Vec3::ZERO;
        for (i, b) in s.bins.iter().enumerate().filter(|b| b.1.wave != [0.0; 2]) {
            let (c, i) = (i / (BINS * BINS), i % (BINS * BINS));
            let half = BINS as f32 / 2.0;
            let k = Vec2::new((i % BINS) as f32 - half, (i / BINS) as f32 - half) * (TAU / SEA_EDGE[c]);
            let (sin, cos) = (k.dot(p) - (b.turns * turn).fract() * TAU).sin_cos();
            let (up, side) = (b.wave[0] * cos - b.wave[1] * sin, b.wave[0] * sin + b.wave[1] * cos);
            let u = k / k.length() * (-2.0 * side * 0.85);
            o += Vec3::new(u.x, 2.0 * up, u.y);
        }
        o
    }
    #[test]
    fn the_quick_way_finds_the_same_waves() {
        let (s, f) = sea();
        for k in 0..12 {
            let p = Vec2::new(k as f32 * 37.3 - 150.0, k as f32 * -21.7 + 900.0);
            let (a, b) = (f.offset(p), slow(&s, 0.37, p));
            assert!((a - b).length() < 0.05 * s.height, "{a} {b} {}", s.height);
        }
    }
    #[test]
    fn a_place_shows_the_water_that_is_there_now() {
        let (s, f) = sea();
        let q = Vec2::new(31.0, -77.0);
        let o = f.offset(q);
        let (y, _, up) = f.at(q + Vec2::new(o.x, o.z), |_| 1.0);
        assert!((y - o.y).abs() < 0.02 * s.height && up.y > 0.7, "{y} {o} {up}");
        // Über flachem Grund bleibt weniger davon
        assert!(f.at(q, |_| 0.0).0 == 0.0);
    }
    #[test]
    fn speed_is_the_change_of_height() {
        let (s, f) = sea();
        let (mut later, dt) = (Field::default(), 0.05);
        later.fill(&s.bins, 0.37 + dt / ROUND as f32, 0.85);
        for k in 0..8 {
            let p = Vec2::new(k as f32 * 19.0, k as f32 * 47.0);
            let v = (later.offset(p).y - f.offset(p).y) / dt;
            let mean = (f.speed(p).y + later.speed(p).y) * 0.5;
            assert!((v - mean).abs() < 0.12, "{v} {mean}");
        }
    }
    #[test]
    fn crests_are_squeezed() {
        let (_, f) = sea();
        let (mut high, mut low) = (0.0, 0.0);
        for k in 0..4000 {
            let p = Vec2::new((k % 63) as f32 * 7.1, (k / 63) as f32 * 9.3);
            let s = f.squeeze(p);
            *(if f.offset(p).y > 0.0 { &mut high } else { &mut low }) += s;
        }
        assert!(high > 0.0 && low < 0.0, "{high} {low}");
    }
}
