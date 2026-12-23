//! Ein Haufen für Zahlen, die nie kleiner werden als die zuletzt geholte (Radix Heap nach Ahuja u. a. 1990). So kommt
//! das Wasser beim Fluten: Dafür ist er mehrmals so schnell wie `BinaryHeap` und gibt dieselbe Reihenfolge.

pub(super) struct Heap {
    /// Nach dem höchsten Bit, in dem sich eine Zahl von `last` unterscheidet
    piles: [Vec<u64>; 65],
    last: u64,
    count: usize,
}
impl Default for Heap {
    fn default() -> Self {
        Self { piles: std::array::from_fn(|_| vec![]), last: 0, count: 0 }
    }
}
impl Heap {
    pub fn push(&mut self, k: u64) {
        debug_assert!(k >= self.last || self.count == 0);
        self.piles[Self::pile(k, self.last)].push(k);
        self.count += 1;
    }
    fn pile(k: u64, last: u64) -> usize {
        64 - (k ^ last).leading_zeros() as usize
    }
    pub fn pop(&mut self) -> Option<u64> {
        if self.count == 0 {
            return None;
        }
        self.count -= 1;
        if self.piles[0].is_empty() {
            let i = self.piles.iter().position(|p| !p.is_empty())?;
            let mut all = std::mem::take(&mut self.piles[i]);
            self.last = all.iter().copied().min()?;
            for k in all.drain(..) {
                self.piles[Self::pile(k, self.last)].push(k);
            }
            // Den Platz behalten
            self.piles[i] = all;
        }
        self.piles[0].pop()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_gives_back_everything_in_order() {
        let (mut h, mut seed, mut last, mut got) = (Heap::default(), 7u32, 0, 0);
        for _ in 0..500 {
            h.push((crate::noise::next(&mut seed) * 1e6) as u64);
        }
        while let Some(k) = h.pop() {
            assert!(k >= last);
            (last, got) = (k, got + 1);
            if got < 3000 && crate::noise::next(&mut seed) < 0.9 {
                h.push(k + (crate::noise::next(&mut seed) * 1e5) as u64);
            }
        }
        assert!(got > 500 && h.count == 0);
    }
}
