//! Zufall mit Anfangswert: Gleicher Anfang, gleiche Folge.
pub struct Dice(u64);
impl Dice {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5EED)
    }
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// 0 bis unter 1
    pub fn f(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    pub fn pick(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn even_and_repeatable() {
        let (mut a, mut b) = (Dice::new(7), Dice::new(7));
        let v: Vec<f32> = (0..4000).map(|_| a.f()).collect();
        assert!(v.iter().all(|x| (0.0..1.0).contains(x) && *x == b.f()));
        let mean = v.iter().sum::<f32>() / v.len() as f32;
        assert!((mean - 0.5).abs() < 0.02, "{mean}");
        assert!((0..100).all(|_| a.pick(3) < 3));
    }
}
