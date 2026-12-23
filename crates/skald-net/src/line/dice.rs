//! Zufall für die gerechnete Leitung und für Prüfungen. Nicht für Schlüssel.

#[derive(Clone, Debug)]
pub struct Dice(pub u64);
impl Dice {
    // SplitMix64
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// 0 bis unter 1
    pub fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn below(&mut self, n: u32) -> u32 {
        (self.unit() * n as f64) as u32
    }
    pub fn chance(&mut self, p: f64) -> bool {
        self.unit() < p
    }
    /// Nie negativ, im Mittel `mean`, selten viel mehr: so kommen Pakete in echten Netzen zu spät
    pub fn tail(&mut self, mean: f64) -> f64 {
        -(1.0 - self.unit()).ln() * mean
    }
}
