//! Messwerte der letzten Bilder: Mittel und Ausreißer.
use std::collections::VecDeque;

#[derive(Default)]
pub struct Meter {
    /// Bildabstand, Rechenzeit CPU, Zeit GPU (ms)
    pub frames: VecDeque<[f32; 3]>,
}
impl Meter {
    pub fn push(&mut self, v: [f32; 3]) {
        self.frames.push_back(v);
        if self.frames.len() > 600 {
            self.frames.pop_front();
        }
    }
    pub fn avg(&self, n: usize) -> [f32; 3] {
        let k = self.frames.len().min(n).max(1) as f32;
        let mut s = [0.0; 3];
        for f in self.frames.iter().rev().take(n) {
            (0..3).for_each(|i| s[i] += f[i] / k);
        }
        s
    }
    /// Bildabstand, den nur 1 % der Bilder überschreiten
    pub fn worst(&self) -> f32 {
        let mut v: Vec<f32> = self.frames.iter().map(|f| f[0]).collect();
        v.sort_by(f32::total_cmp);
        v.get((v.len() as f32 * 0.99) as usize).or(v.last()).copied().unwrap_or(0.0)
    }
}
