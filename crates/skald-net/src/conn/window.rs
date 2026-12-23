//! Welche Paketnummern schon da waren: gegen doppelte und wieder eingespielte Pakete und für die Bestätigung.

const WORDS: usize = 16;
const WIDTH: u64 = (WORDS * 64) as u64;

#[derive(Default)]
pub(super) struct Window {
    /// Größte Nummer + 1
    top: u64,
    bits: [u64; WORDS],
}
impl Window {
    /// Volle Nummer zu ihren unteren 16 Bits: die nächste an dem, was erwartet wird
    pub fn full(&self, low: u16) -> Option<u64> {
        let near = self.top as i64;
        let d = (low as i64 - near).rem_euclid(1 << 16);
        let d = if d >= 1 << 15 { d - (1 << 16) } else { d };
        u64::try_from(near + d).ok()
    }
    /// Neu und nicht zu alt?
    pub fn is_new(&self, n: u64) -> bool {
        n >= self.top || (self.top - n <= WIDTH && !self.has(n))
    }
    fn has(&self, n: u64) -> bool {
        self.bits[(n / 64) as usize % WORDS] >> (n % 64) & 1 == 1
    }
    /// Erst merken, wenn das Paket echt ist. Gibt zurück, ob es das neueste war
    pub fn add(&mut self, n: u64) -> bool {
        let newest = n >= self.top;
        if newest {
            // Übersprungene Nummern gelten als nicht gesehen
            let from = self.top.max((n + 1).saturating_sub(WIDTH));
            for k in from..n {
                self.bits[(k / 64) as usize % WORDS] &= !(1 << (k % 64));
            }
            self.top = n + 1;
        }
        self.bits[(n / 64) as usize % WORDS] |= 1 << (n % 64);
        newest
    }
    /// Neueste Nummer und je ein Bit für die 32 davor
    pub fn report(&self) -> Option<(u16, u32)> {
        let last = self.top.checked_sub(1)?;
        let bits = (0..32).filter(|k| last > *k && self.has(last - 1 - k));
        Some((last as u16, bits.fold(0, |b, k| b | 1 << k)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_grow_beyond_16_bits() {
        let mut w = Window::default();
        for n in 0..200_000u64 {
            assert_eq!(w.full(n as u16), Some(n));
            w.add(n);
        }
        assert_eq!(w.full((199_990 % 65536) as u16), Some(199_990));
        assert_eq!(Window::default().full(65_535), None);
    }
    #[test]
    fn nothing_counts_twice() {
        let mut w = Window::default();
        (0..5000).for_each(|n| _ = w.add(n));
        assert_eq!(w.report(), Some((4999, u32::MAX)));
        let mut w = Window::default();
        w.add(5);
        w.add(3);
        assert!(!w.is_new(5) && !w.is_new(3) && w.is_new(4) && w.is_new(6));
        assert_eq!(w.report(), Some((5, 0b10)));
        w.add(5000);
        assert!(!w.is_new(3000) && w.is_new(4990) && w.report() == Some((5000, 0)));
    }
}
