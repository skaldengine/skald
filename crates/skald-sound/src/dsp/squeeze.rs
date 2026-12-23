//! Lautes zähmen: Kompressor für einen Bus, Begrenzer für den Ausgang.
use crate::{BLOCK, RATE, db, gain};
use serde::Deserialize;

/// Kompressor. Zeiten in Sekunden, Pegel in dB
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Squeeze {
    /// Ab diesem Pegel wird leiser gemacht
    pub over: f32,
    /// 4 = von 4 dB darüber bleibt 1 dB
    pub ratio: f32,
    /// Weicher Übergang um `over`
    pub knee: f32,
    pub attack: f32,
    pub release: f32,
    /// Danach lauter
    pub makeup: f32,
}
impl Default for Squeeze {
    fn default() -> Self {
        Self { over: -18.0, ratio: 3.0, knee: 6.0, attack: 0.008, release: 0.18, makeup: 0.0 }
    }
}
impl Squeeze {
    /// Änderung in dB bei diesem Pegel
    fn change(&self, level: f32) -> f32 {
        let (x, k) = (level - self.over, self.knee.max(0.01));
        let over = if x <= -k / 2.0 {
            0.0
        } else if x >= k / 2.0 {
            x
        } else {
            (x + k / 2.0).powi(2) / (2.0 * k)
        };
        -over * (1.0 - 1.0 / self.ratio.max(1.0))
    }
}
const PART: usize = 16;

#[derive(Default)]
pub struct Squeezer {
    power: f32,
    /// Jetzige Änderung in dB
    pub by: f32,
    last: f32,
}
impl Squeezer {
    /// Alle Kanäle gemeinsam, damit die Mitte in der Mitte bleibt
    pub fn run(&mut self, s: &Squeeze, x: &mut [[f32; BLOCK]], n: usize) {
        let k = |t: f32| 1.0 - (-(PART as f32) / (RATE as f32 * t.max(1e-4))).exp();
        let (up, down, rms) = (k(s.attack), k(s.release), k(0.004));
        if self.last == 0.0 {
            self.last = gain(s.makeup);
        }
        for i in (0..n).step_by(PART) {
            let end = (i + PART).min(n);
            let e = x.iter().map(|c| c[i..end].iter().map(|x| x * x).sum::<f32>()).fold(0.0, f32::max);
            self.power += (e / (end - i) as f32 * 2.0 - self.power) * rms;
            let want = s.change(db(self.power.sqrt()));
            self.by += (want - self.by) * if want < self.by { up } else { down };
            let g = gain(self.by + s.makeup);
            let step = (g - self.last) / (end - i) as f32;
            for c in x.iter_mut() {
                c[i..end].iter_mut().enumerate().for_each(|(k, x)| *x *= self.last + step * (k + 1) as f32);
            }
            self.last = g;
        }
    }
}

/// Vorausschau in Abtastungen (1,5 ms)
const AHEAD: usize = 72;

/// Begrenzer: schaut voraus und ist schon leiser, wenn die Spitze kommt. Nichts übersteigt die Grenze.
pub struct Limiter {
    line: Vec<[f32; AHEAD]>,
    /// Nötige Verstärkung und ihr gehaltenes Minimum, je Abtastung
    need: [f32; AHEAD],
    held: [f32; AHEAD],
    sum: f64,
    free: f32,
    before: Vec<f32>,
    at: usize,
    pub by: f32,
}
impl Limiter {
    pub fn new(channels: usize) -> Self {
        Self {
            line: vec![[0.0; AHEAD]; channels],
            need: [1.0; AHEAD],
            held: [1.0; AHEAD],
            sum: AHEAD as f64,
            free: 1.0,
            before: vec![0.0; channels],
            at: 0,
            by: 1.0,
        }
    }
    pub fn run(&mut self, top: f32, x: &mut [[f32; BLOCK]], n: usize) {
        let back = 1.0 - (-1.0 / (RATE as f32 * 0.12)).exp();
        self.by = 1.0;
        for i in 0..n {
            let mut p = 0.0f32;
            for (c, b) in x.iter().zip(&mut self.before) {
                // Auch zwischen zwei Abtastungen kann die Welle höher sein
                p = p.max(c[i].abs()).max(((c[i] + *b) * 0.5).abs() * 1.15);
                *b = c[i];
            }
            self.need[self.at] = if p > top { top / p } else { 1.0 };
            let low = self.need.iter().copied().fold(1.0, f32::min);
            self.free = low.min(self.free + (low - self.free) * back);
            self.sum += (self.free - self.held[self.at]) as f64;
            self.held[self.at] = self.free;
            let g = (self.sum / AHEAD as f64) as f32;
            self.by = self.by.min(g);
            for (c, l) in x.iter_mut().zip(&mut self.line) {
                (c[i], l[self.at]) = ((l[self.at] * g).clamp(-top, top), c[i]);
            }
            self.at = (self.at + 1) % AHEAD;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(f: &mut dyn FnMut(&mut [[f32; BLOCK]]), a: f32, secs: f32) -> f32 {
        let (mut most, blocks) = (0.0f32, (secs * RATE as f32) as usize / BLOCK);
        for b in 0..blocks {
            let mut x = [std::array::from_fn(|i| a * ((b * BLOCK + i) as f32 * 0.05).sin())];
            f(&mut x);
            if b > blocks / 2 {
                most = x[0].iter().fold(most, |m, x| m.max(x.abs()));
            }
        }
        most
    }
    #[test]
    fn compressor_keeps_a_quarter_of_the_excess() {
        let s = Squeeze { over: -20.0, ratio: 4.0, knee: 0.0, ..Default::default() };
        let mut c = Squeezer::default();
        let l = db(run(&mut |x| c.run(&s, x, BLOCK), 1.0, 2.0));
        assert!((l + 15.0).abs() < 0.8, "{l}");
        let l = db(run(&mut |x| c.run(&s, x, BLOCK), 0.03, 3.0));
        assert!((l - db(0.03)).abs() < 0.3, "{l}");
    }
    #[test]
    fn limiter_never_lets_peaks_through() {
        let mut l = Limiter::new(1);
        let mut x = [[0.0; BLOCK]];
        x[0][100] = 5.0;
        x[0][101] = -7.0;
        for _ in 0..3 {
            l.run(0.9, &mut x, BLOCK);
            assert!(x[0].iter().all(|x| x.abs() <= 0.9));
        }
        assert!(run(&mut |x| l.run(0.9, x, BLOCK), 0.5, 1.0) > 0.49);
    }
}
