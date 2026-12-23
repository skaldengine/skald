//! Drei Bänder mit eigener Lautstärke. Luft, Wände und Umwege dämpfen hoch stärker als tief.
use crate::RATE;

/// Grenzen der Bänder in Hz
pub const LOW: f32 = 400.0;
pub const HIGH: f32 = 3500.0;

fn pole(hz: f32) -> f32 {
    1.0 - (-std::f32::consts::TAU * hz / RATE as f32).exp()
}
/// Zerlegt mit zwei einpoligen Filtern: Stehen alle Bänder auf 1, kommt genau das Eingangssignal heraus.
#[derive(Clone, Copy, Default)]
pub struct Bands {
    low: f32,
    high: f32,
    now: [f32; 3],
    set: bool,
}
impl Bands {
    /// Mit weichem Übergang zu den Faktoren `to` am Ende des Blocks
    pub fn run(&mut self, x: &mut [f32], to: [f32; 3]) {
        if !self.set {
            (self.now, self.set) = (to, true);
        }
        let (a, b) = (pole(LOW), pole(HIGH));
        let step = [0, 1, 2].map(|i| (to[i] - self.now[i]) / x.len().max(1) as f32);
        let mut g = self.now;
        for x in x {
            for i in 0..3 {
                g[i] += step[i];
            }
            self.low += a * (*x - self.low);
            self.high += b * (*x - self.high);
            *x = self.low * g[0] + (self.high - self.low) * g[1] + (*x - self.high) * g[2];
        }
        self.now = to;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn open_bands_change_nothing_and_closed_ones_are_silent() {
        let mut b = Bands::default();
        let mut x: Vec<f32> = (0..500).map(|i| (i as f32 * 0.3).sin()).collect();
        let y = x.clone();
        b.run(&mut x, [1.0; 3]);
        assert!(x.iter().zip(&y).all(|(a, b)| (a - b).abs() < 1e-5));
        b.run(&mut x, [0.0; 3]);
        b.run(&mut x, [0.0; 3]);
        assert!(x.iter().all(|a| a.abs() < 1e-6));
    }
}
