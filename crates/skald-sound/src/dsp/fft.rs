//! Schnelle Fourier-Transformation für Bilder vom Klang.
use std::f32::consts::TAU;

/// Zweierpotenz als Länge
pub struct Fft {
    n: usize,
    turn: Vec<[f32; 2]>,
}
impl Fft {
    pub fn new(n: usize) -> Self {
        assert!(n.is_power_of_two());
        Self { n, turn: (0..n / 2).map(|i| (-TAU * i as f32 / n as f32).sin_cos()).map(|(s, c)| [c, s]).collect() }
    }
    pub fn run(&self, v: &mut [[f32; 2]]) {
        let n = self.n;
        assert_eq!(v.len(), n);
        let bits = n.trailing_zeros();
        for i in 0..n {
            let j = i.reverse_bits() >> (usize::BITS - bits);
            if i < j {
                v.swap(i, j);
            }
        }
        let mut len = 2;
        while len <= n {
            let step = n / len;
            for part in v.chunks_exact_mut(len) {
                let (a, b) = part.split_at_mut(len / 2);
                for (k, (x, y)) in a.iter_mut().zip(b).enumerate() {
                    let w = self.turn[k * step];
                    let t = [y[0] * w[0] - y[1] * w[1], y[0] * w[1] + y[1] * w[0]];
                    *y = [x[0] - t[0], x[1] - t[1]];
                    *x = [x[0] + t[0], x[1] + t[1]];
                }
            }
            len *= 2;
        }
    }
    /// Beträge der ersten Hälfte, gefenstert. Ein voller Sinus ergibt 1
    pub fn levels(&self, x: &[f32]) -> Vec<f32> {
        let n = self.n;
        let w = |i: usize| 0.5 - 0.5 * (TAU * i as f32 / n as f32).cos();
        let mut v: Vec<[f32; 2]> = (0..n).map(|i| [x.get(i).copied().unwrap_or(0.0) * w(i), 0.0]).collect();
        self.run(&mut v);
        v[..n / 2].iter().map(|c| (c[0] * c[0] + c[1] * c[1]).sqrt() * 4.0 / n as f32).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_a_tone() {
        let f = Fft::new(1024);
        let x: Vec<f32> = (0..1024).map(|i| (TAU * 32.0 * i as f32 / 1024.0).sin()).collect();
        let l = f.levels(&x);
        assert!((l[32] - 1.0).abs() < 0.01 && l[100] < 1e-3);
    }
}
