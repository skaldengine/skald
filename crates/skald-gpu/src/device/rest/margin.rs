use crate::SPARE;

const LEAST: i64 = SPARE.as_micros() as i64;
const MOST: i64 = LEAST + 8_000;
const CUSHION: i64 = 300;
const BLOCK: i64 = 1_000_000;
const BLOCKS: usize = 10;

#[derive(Default)]
pub struct Margin {
    highest: [i64; BLOCKS],
    spent: i64,
}
impl Margin {
    pub fn now(&self) -> i64 {
        let highest = self.highest.iter().copied().max().unwrap_or(0);
        (highest + CUSHION).clamp(LEAST, MOST)
    }
    pub fn learn(&mut self, needed: i64) {
        self.highest[0] = self.highest[0].max(needed);
    }
    pub fn pass(&mut self, time: i64) {
        self.spent += time;
        if self.spent >= BLOCK {
            self.spent = 0;
            self.highest.rotate_right(1);
            self.highest[0] = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grows_at_once_and_relaxes_after_ten_seconds() {
        let mut m = Margin::default();
        assert_eq!(m.now(), LEAST);
        m.learn(4_000);
        assert_eq!(m.now(), 4_000 + CUSHION);
        (0..89).for_each(|_| m.pass(100_000));
        m.learn(2_000);
        assert_eq!(m.now(), 4_000 + CUSHION);
        (0..11).for_each(|_| m.pass(100_000));
        assert_eq!(m.now(), 2_000 + CUSHION);
        (0..100).for_each(|_| m.pass(100_000));
        assert_eq!(m.now(), LEAST);
    }
    #[test]
    fn never_leaves_its_bounds() {
        let mut m = Margin::default();
        m.learn(1_000_000);
        assert_eq!(m.now(), MOST);
        let mut m = Margin::default();
        m.learn(0);
        assert_eq!(m.now(), LEAST);
    }
}
