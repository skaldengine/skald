//! Zahlenreihen zusammenfassen. Mittelwerte verstecken Ruckler, deshalb stehen die schlechtesten Bilder daneben.
use serde::{Deserialize, Serialize};

/// Zeiten einer Reihe in ms
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Times {
    pub mean: f32,
    pub median: f32,
    /// Mittel der schlechtesten 1 % und 0,1 %
    pub worst_1: f32,
    pub worst_01: f32,
    pub longest: f32,
}
#[derive(Clone, Debug, Default)]
pub struct Series(pub Vec<f32>);
impl Series {
    pub fn push(&mut self, v: f32) {
        self.0.push(v);
    }
    pub fn times(&self) -> Times {
        if self.0.is_empty() {
            return Times::default();
        }
        let mut v = self.0.clone();
        v.sort_by(|a, b| b.total_cmp(a));
        let mean = |s: &[f32]| s.iter().sum::<f32>() / s.len() as f32;
        // Wenigstens eines, sonst gäbe es bei kurzen Läufen keinen schlechtesten Wert
        let top = |share: usize| mean(&v[..(v.len() / share).max(1)]);
        Times { mean: mean(&v), median: v[v.len() / 2], worst_1: top(100), worst_01: top(1000), longest: v[0] }
    }
}
impl FromIterator<f32> for Series {
    fn from_iter<I: IntoIterator<Item = f32>>(i: I) -> Self {
        Self(i.into_iter().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_worst_frames_are_not_hidden() {
        let mut s: Series = (0..1990).map(|_| 10.0).collect();
        (0..9).for_each(|_| s.push(30.0));
        s.push(80.0);
        let t = s.times();
        assert!(t.mean < 10.2 && t.median == 10.0 && t.longest == 80.0);
        assert!((t.worst_1 - (80.0 + 9.0 * 30.0 + 10.0 * 10.0) / 20.0).abs() < 0.1, "{t:?}");
        assert!((t.worst_01 - 55.0).abs() < 1e-3);
    }
    #[test]
    fn nothing_measured_is_zero() {
        assert_eq!(Series::default().times(), Times::default());
    }
}
