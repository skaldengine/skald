//! Wo ein Fluss steil hinabgeht, gleitet er nicht über eine Rampe: Er fällt über Stufen in Becken. Flache Strecken bleiben
//! glatt, an Klippen werden aus den Stufen Wasserfälle.
use crate::noise::{hash, next, smooth};
use glam::Vec2;

pub(super) struct Steps {
    /// 0 = Rampe, 1 = Becken mit ebenem Spiegel
    pub amount: f32,
    pub seed: u32,
}
/// Ab diesem Gefälle beginnen sie, und ab hier sind sie ganz da
const FROM: f32 = 0.035;
const FULL: f32 = 0.07;

impl Steps {
    /// `y`: Höhe des Spiegels an den Punkten von `line`, nirgends steigend. Das bleibt so, und tiefer als bis zum nächsten
    /// Becken gräbt er sich nie ein
    pub fn cut(&self, line: &[Vec2], y: &mut [f32], wide: impl Fn(usize) -> f32) {
        let last = line.len() - 1;
        let mut i = 0;
        while self.amount > 0.0 && i + 2 < last {
            // Bäche springen in kurzen Schritten, breite Flüsse in langen, keiner im Takt
            let mut dice = hash(i as i32, 0, self.seed ^ 0x57E9);
            let want = (wide(i) * (0.7 + 1.5 * next(&mut dice))).clamp(3.0, 16.0);
            let (mut j, mut run) = (i, 0.0);
            while j < last && (run < want || j < i + 2) {
                run += line[j].distance(line[j + 1]);
                j += 1;
            }
            let fall = (y[i] - y[j]) / run.max(0.1);
            let k = self.amount * smooth(FROM, FULL, fall);
            if k <= 0.0 {
                i += 1;
                continue;
            }
            let pool = y[j];
            y[i + 1..j].iter_mut().for_each(|y| *y += (pool - *y) * k);
            i = j;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_ramp_becomes_steps_and_never_climbs() {
        let line: Vec<Vec2> = (0..200).map(|k| Vec2::X * k as f32 * 2.0).collect();
        let ramp = |k: usize| if k < 100 { 50.0 } else { 50.0 - (k - 100) as f32 * 0.4 };
        let mut y: Vec<f32> = (0..200).map(ramp).collect();
        Steps { amount: 1.0, seed: 3 }.cut(&line, &mut y, |_| 5.0);
        assert!(y.windows(2).all(|w| w[1] <= w[0] + 1e-4));
        // Oben ist nichts geschehen, unten kommt er so tief an wie zuvor
        assert!((0..90).all(|k| y[k] == 50.0) && (y[199] - ramp(199)).abs() < 1e-3);
        let flat = y[105..195].windows(2).filter(|w| w[0] - w[1] < 0.02).count();
        let steep = y[105..195].windows(2).filter(|w| w[0] - w[1] > 0.7).count();
        assert!(flat > 30 && steep > 8, "{flat} {steep}");
        assert!(y.iter().enumerate().all(|(k, y)| *y > ramp(k) - 4.0 && *y <= ramp(k) + 1e-3));
    }
}
