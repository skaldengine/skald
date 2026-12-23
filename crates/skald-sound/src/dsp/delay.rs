//! Ringspeicher, aus dem man beliebig weit zurück lesen kann.
use super::hermite;

pub struct Delay {
    buf: Vec<f32>,
    at: usize,
}
impl Delay {
    /// Platz für mindestens `n` Abtastungen
    pub fn new(n: usize) -> Self {
        Self { buf: vec![0.0; (n + 4).next_power_of_two()], at: 0 }
    }
    #[inline]
    pub fn push(&mut self, x: f32) {
        self.at = (self.at + 1) & (self.buf.len() - 1);
        self.buf[self.at] = x;
    }
    /// Was vor `d` Abtastungen kam, 0 = das Letzte
    #[inline]
    pub fn get(&self, d: usize) -> f32 {
        self.buf[self.at.wrapping_sub(d) & (self.buf.len() - 1)]
    }
    /// Zwischen zwei Abtastungen, `d` mindestens 1
    #[inline]
    pub fn between(&self, d: f32) -> f32 {
        let i = d as usize;
        hermite([self.get(i - 1), self.get(i), self.get(i + 1), self.get(i + 2)], d - i as f32)
    }
    pub fn max(&self) -> usize {
        self.buf.len() - 4
    }
    pub fn clear(&mut self) {
        self.buf.fill(0.0);
    }
}
