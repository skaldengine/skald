//! Zufall für Klänge: Rauschen und langsam wandernde Werte. Gleicher Keim, gleicher Klang.
use crate::RATE;

#[derive(Clone, Copy)]
pub struct Noise(u32);
impl Noise {
    pub fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(0x9E3779B9) | 1)
    }
    /// 0..1
    #[inline]
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }
    /// Weißes Rauschen, -1..1
    #[inline]
    pub fn white(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
}
/// Wandert weich zwischen zufälligen Werten in 0..1, im Mittel `hz` neue Ziele je Sekunde
#[derive(Clone, Copy)]
pub struct Slow {
    from: f32,
    to: f32,
    t: f32,
    step: f32,
    hz: f32,
}
impl Slow {
    pub fn new(hz: f32, r: &mut Noise) -> Self {
        Self { from: r.unit(), to: r.unit(), t: r.unit(), step: hz / RATE as f32, hz }
    }
    /// `n` Abtastungen weiter
    #[inline]
    pub fn next(&mut self, n: usize, r: &mut Noise) -> f32 {
        self.t += self.step * n as f32;
        if self.t >= 1.0 {
            (self.from, self.to, self.t) = (self.to, r.unit(), 0.0);
            self.step = self.hz * r.range(0.6, 1.6) / RATE as f32;
        }
        let k = self.t * self.t * (3.0 - 2.0 * self.t);
        self.from + (self.to - self.from) * k
    }
}
