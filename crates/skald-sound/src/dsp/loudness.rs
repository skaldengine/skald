//! Lautheit nach ITU-R BS.1770 / EBU R128: so laut, wie das Ohr es findet, in LUFS.
use super::biquad::{Biquad, Coef};
use crate::RATE;

/// Zehn Teile je Sekunde, vier davon sind die gleitende Messung
const PART: usize = RATE as usize / 10;
/// Fächer zu 0,1 LU ab -70 LUFS
const BINS: usize = 800;

pub struct Loudness {
    c: [Coef; 2],
    z: Vec<[Biquad; 2]>,
    sum: f64,
    n: usize,
    /// Letzte drei Sekunden in Zehnteln
    last: [f64; 30],
    at: usize,
    bins: Box<[u32; BINS]>,
    pub peak: f32,
}
fn lufs(e: f64) -> f32 {
    if e < 1e-12 { -120.0 } else { (-0.691 + 10.0 * e.log10()) as f32 }
}
impl Loudness {
    pub fn new(channels: usize) -> Self {
        Self {
            c: [
                Coef::raw([1.53512485958697, -2.69169618940638, 1.19839281085285, -1.69065929318241, 0.73248077421585]),
                Coef::raw([1.0, -2.0, 1.0, -1.99004745483398, 0.99007225036621]),
            ],
            z: vec![Default::default(); channels],
            sum: 0.0,
            n: 0,
            last: [0.0; 30],
            at: 0,
            bins: vec![0; BINS].try_into().unwrap(),
            peak: 0.0,
        }
    }
    /// Ein Block, ein Schnitt je Kanal
    pub fn run(&mut self, x: &[&[f32]]) {
        let n = x.first().map_or(0, |c| c.len());
        for i in 0..n {
            for (c, z) in x.iter().zip(&mut self.z) {
                self.peak = self.peak.max(c[i].abs());
                let y = z[0].tick(&self.c[0], c[i]);
                let y = z[1].tick(&self.c[1], y) as f64;
                self.sum += y * y;
            }
            self.n += 1;
            if self.n == PART {
                self.close();
            }
        }
    }
    fn close(&mut self) {
        self.last[self.at % 30] = self.sum / PART as f64;
        self.at += 1;
        (self.sum, self.n) = (0.0, 0);
        if self.at >= 4 {
            let l = self.momentary();
            if l > -70.0 {
                self.bins[(((l + 70.0) * 10.0) as usize).min(BINS - 1)] += 1;
            }
        }
    }
    fn mean(&self, n: usize) -> f32 {
        let n = n.min(self.at.max(1));
        lufs((0..n).map(|i| self.last[(self.at + 29 - i) % 30]).sum::<f64>() / n as f64)
    }
    /// Letzte 0,4 s
    pub fn momentary(&self) -> f32 {
        self.mean(4)
    }
    /// Letzte 3 s
    pub fn short(&self) -> f32 {
        self.mean(30)
    }
    /// Seit Beginn, Pausen zählen nicht
    pub fn integrated(&self) -> f32 {
        let mean = |from: usize| {
            let e = |i: usize| 10f64.powf((i as f64 / 10.0 - 70.0 + 0.05 + 0.691) / 10.0);
            let (s, n) = self
                .bins
                .iter()
                .enumerate()
                .skip(from)
                .fold((0.0, 0u64), |(s, n), (i, c)| (s + e(i) * *c as f64, n + *c as u64));
            if n == 0 { 0.0 } else { s / n as f64 }
        };
        let gate = lufs(mean(0)) - 10.0;
        lufs(mean(((gate + 70.0) * 10.0).max(0.0) as usize))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_full_tone_measures_as_the_standard_says() {
        // 997 Hz mit vollem Pegel auf einem Kanal ist -3,01 LUFS
        let x: Vec<f32> =
            (0..RATE as usize * 4).map(|i| (i as f64 * 997.0 * std::f64::consts::TAU / 48000.0).sin() as f32).collect();
        let mut l = Loudness::new(1);
        l.run(&[&x]);
        assert!((l.integrated() + 3.01).abs() < 0.1, "{}", l.integrated());
        assert!((l.short() + 3.01).abs() < 0.1);
    }
}
