//! Zufall ohne Zustand: eine Zahl aus Saat, Schritt, Zweck und Zeile. Wer zuerst rechnet, spielt keine Rolle, darum
//! dürfen alle Kerne zugleich würfeln.

/// Gründlich gemischt (splitmix64)
#[inline]
pub fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}
/// Würfel für einen Zweck in einem Schritt
#[derive(Clone, Copy, Debug)]
pub struct Dice(u32);
impl Dice {
    #[inline]
    pub fn new(seed: u64, tick: u32, salt: u32) -> Self {
        Self((mix(seed ^ mix((tick as u64) << 32 | salt as u64)) >> 32) as u32)
    }
    /// 32 zufällige Bits für diese Zeile. Kurz genug, dass die Vektoreinheit acht Zeilen zugleich schafft
    #[inline]
    pub fn bits(self, row: u32) -> u32 {
        let mut x = self.0 ^ row.wrapping_mul(0x9E37_79B1);
        x = (x ^ (x >> 16)).wrapping_mul(0x7FEB_352D);
        x = (x ^ (x >> 15)).wrapping_mul(0x846C_A68B);
        x ^ (x >> 16)
    }
    /// 0 ≤ x < 1
    #[inline]
    pub fn f(self, row: u32) -> f32 {
        (self.bits(row) >> 8) as f32 * (1.0 / 16_777_216.0)
    }
    #[inline]
    pub fn range(self, row: u32, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f(row)
    }
    /// Ganze Zahl von 0 bis n - 1
    #[inline]
    pub fn pick(self, row: u32, n: usize) -> usize {
        ((self.bits(row) as u64 * n as u64) >> 32) as usize
    }
    /// Ein anderer Würfel, der von diesem abhängt
    #[inline]
    pub fn then(self, salt: u32) -> Self {
        Self(self.bits(salt ^ 0x5bd1_e995))
    }
}
/// Glattes Rauschen von 0 bis 1 mit Flecken von `size` Metern, zwei Schichten
pub fn noise(x: f32, z: f32, size: f32, seed: u64) -> f32 {
    let one = |x: f32, z: f32, salt: u32| {
        let (i, j) = (x.floor(), z.floor());
        let (u, v) = (x - i, z - j);
        let (u, v) = (u * u * (3.0 - 2.0 * u), v * v * (3.0 - 2.0 * v));
        let d = Dice::new(seed, 0, salt);
        let at = |a: f32, b: f32| d.f(((i + a) as i32 as u32).wrapping_mul(0x2_7D4B) ^ ((j + b) as i32 as u32) << 8);
        let row = |b: f32| at(0.0, b) + (at(1.0, b) - at(0.0, b)) * u;
        row(0.0) + (row(1.0) - row(0.0)) * v
    };
    let k = 1.0 / size.max(1e-3);
    one(x * k, z * k, 11) * 0.67 + one(x * k * 2.3 + 7.1, z * k * 2.3, 12) * 0.33
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fair() {
        let d = Dice::new(7, 3, 1);
        let n = 100_000;
        let mean = (0..n).map(|r| d.f(r) as f64).sum::<f64>() / n as f64;
        assert!((mean - 0.5).abs() < 0.005, "{mean}");
        let mut bins = [0; 16];
        (0..n).for_each(|r| bins[d.pick(r, 16)] += 1);
        assert!(bins.iter().all(|b| (5800..6700).contains(b)), "{bins:?}");
        assert_ne!(d.bits(1), Dice::new(7, 4, 1).bits(1));
    }
}
