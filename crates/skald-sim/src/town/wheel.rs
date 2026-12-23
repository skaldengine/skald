//! Wecker: Jeder nennt den Schritt, in dem bei ihm etwas geschieht, und kostet bis dahin nichts.

const SIZE: usize = 4096;

#[derive(Clone, Debug)]
pub struct Wheel {
    at: Vec<Vec<u32>>,
}
impl Default for Wheel {
    fn default() -> Self {
        Self { at: vec![vec![]; SIZE] }
    }
}
impl Wheel {
    pub fn add(&mut self, row: usize, tick: u32) {
        self.at[tick as usize % SIZE].push(row as u32);
    }
    /// Wer jetzt dran ist, der Reihe nach und jeder einmal. `until`: Spalte mit dem Schritt je Zeile. Wer inzwischen
    /// etwas anderes vorhat, steht dort mit einer anderen Zahl
    pub fn due(&mut self, now: u32, until: &[u32], live: &[u32]) -> Vec<u32> {
        let mut all = std::mem::take(&mut self.at[now as usize % SIZE]);
        all.sort_unstable();
        all.dedup();
        all.retain(|r| {
            let r = *r as usize;
            if r >= live.len() || live[r] == 0 {
                return false;
            }
            if until[r] > now && until[r] as usize % SIZE == now as usize % SIZE {
                self.at[now as usize % SIZE].push(r as u32);
            }
            until[r] == now
        });
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rings_once_and_far_ahead() {
        let mut w = Wheel::default();
        let (mut until, live) = (vec![3, 5, 3 + SIZE as u32], vec![1; 3]);
        (0..3).for_each(|r| w.add(r, until[r]));
        w.add(0, 3);
        assert_eq!(w.due(3, &until, &live), [0]);
        until[1] = 9;
        w.add(1, 9);
        assert!(w.due(5, &until, &live).is_empty());
        assert_eq!(w.due(9, &until, &live), [1]);
        assert_eq!(w.due(3 + SIZE as u32, &until, &live), [2]);
    }
}
