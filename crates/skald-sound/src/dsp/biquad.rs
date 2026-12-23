//! Filter zweiter Ordnung nach dem „Audio EQ Cookbook“ von Robert Bristow-Johnson.
use crate::RATE;
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    /// Lässt Tiefes durch
    Lowpass,
    Highpass,
    Bandpass,
    /// Hebt oder senkt alles unter der Frequenz
    Low,
    /// Hebt oder senkt eine Stelle
    Peak,
    High,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coef([f32; 5]);
impl Coef {
    pub const OPEN: Self = Self([1.0, 0.0, 0.0, 0.0, 0.0]);
    /// b0, b1, b2, a1, a2
    pub const fn raw(c: [f64; 5]) -> Self {
        Self([c[0] as f32, c[1] as f32, c[2] as f32, c[3] as f32, c[4] as f32])
    }
    pub fn new(s: Shape, hz: f32, q: f32, db: f32) -> Self {
        let w = std::f32::consts::TAU * hz.clamp(10.0, RATE as f32 * 0.47) / RATE as f32;
        let (sin, c) = w.sin_cos();
        let (al, a) = (sin / (2.0 * q.max(0.05)), 10f32.powf(db / 40.0));
        let sq = 2.0 * a.sqrt() * al;
        let (b, a) = match s {
            Shape::Lowpass => ([(1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0], [1.0 + al, -2.0 * c, 1.0 - al]),
            Shape::Highpass => ([(1.0 + c) / 2.0, -1.0 - c, (1.0 + c) / 2.0], [1.0 + al, -2.0 * c, 1.0 - al]),
            Shape::Bandpass => ([al, 0.0, -al], [1.0 + al, -2.0 * c, 1.0 - al]),
            Shape::Peak => ([1.0 + al * a, -2.0 * c, 1.0 - al * a], [1.0 + al / a, -2.0 * c, 1.0 - al / a]),
            Shape::Low => (
                [
                    a * ((a + 1.0) - (a - 1.0) * c + sq),
                    2.0 * a * ((a - 1.0) - (a + 1.0) * c),
                    a * ((a + 1.0) - (a - 1.0) * c - sq),
                ],
                [(a + 1.0) + (a - 1.0) * c + sq, -2.0 * ((a - 1.0) + (a + 1.0) * c), (a + 1.0) + (a - 1.0) * c - sq],
            ),
            Shape::High => (
                [
                    a * ((a + 1.0) + (a - 1.0) * c + sq),
                    -2.0 * a * ((a - 1.0) + (a + 1.0) * c),
                    a * ((a + 1.0) + (a - 1.0) * c - sq),
                ],
                [(a + 1.0) - (a - 1.0) * c + sq, 2.0 * ((a - 1.0) - (a + 1.0) * c), (a + 1.0) - (a - 1.0) * c - sq],
            ),
        };
        Self([b[0] / a[0], b[1] / a[0], b[2] / a[0], a[1] / a[0], a[2] / a[0]])
    }
}
/// Zustand für einen Kanal
#[derive(Clone, Copy, Default, Debug)]
pub struct Biquad([f32; 2]);
impl Biquad {
    #[inline]
    pub fn tick(&mut self, c: &Coef, x: f32) -> f32 {
        let c = &c.0;
        let y = c[0] * x + self.0[0];
        self.0[0] = c[1] * x - c[3] * y + self.0[1];
        self.0[1] = c[2] * x - c[4] * y;
        y
    }
    pub fn run(&mut self, c: &Coef, x: &mut [f32]) {
        for x in x {
            *x = self.tick(c, *x);
        }
        // Winzige Reste kosten sonst viel Zeit
        self.0.iter_mut().filter(|z| z.abs() < 1e-15).for_each(|z| *z = 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn level(c: Coef, hz: f32) -> f32 {
        let (mut b, mut s) = (Biquad::default(), 0.0);
        for i in 0..9600 {
            let y = b.tick(&c, (i as f32 * hz * std::f32::consts::TAU / RATE as f32).sin());
            s += if i >= 4800 { y * y * 2.0 / 4800.0 } else { 0.0 };
        }
        10.0 * s.log10()
    }
    #[test]
    fn filters_do_what_their_name_says() {
        assert!(level(Coef::new(Shape::Lowpass, 500.0, 0.7, 0.0), 5000.0) < -38.0);
        assert!(level(Coef::new(Shape::Lowpass, 500.0, 0.7, 0.0), 50.0).abs() < 0.2);
        assert!((level(Coef::new(Shape::High, 4000.0, 0.7, -12.0), 15000.0) + 12.0).abs() < 0.5);
        assert!((level(Coef::new(Shape::Low, 200.0, 0.7, 6.0), 30.0) - 6.0).abs() < 0.5);
        assert!((level(Coef::new(Shape::Peak, 1000.0, 1.0, -9.0), 1000.0) + 9.0).abs() < 0.2);
    }
}
