//! `[[pool]]`: Wasser, von der Seite gesehen. Seine Oberfläche ist eine Reihe von Federn, die einander anstoßen: Wer
//! hineinspringt, schlägt Wellen, und Loses schwimmt.
use anyhow::{Result, ensure};
use glam::Vec2;
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct PoolDesc {
    pub name: String,
    /// Links, unten, rechts, oben. Oben ist der Wasserspiegel in Ruhe
    pub area: [f32; 4],
    pub layer: String,
    pub order: f32,
    /// Farbe dicht unter der Oberfläche und in der Tiefe
    pub color: [f32; 3],
    pub deep: [f32; 3],
    /// Nach so vielen Metern ist nur noch die Farbe der Tiefe zu sehen
    pub clear: f32,
    /// Höhe der Wellen in Ruhe, in Metern
    pub waves: f32,
    /// Helle Linie obenauf
    pub foam: [f32; 3],
    /// Anteil des gespiegelten Bildes
    pub reflect: f32,
    /// Leuchtet von selbst: Lava, Säure
    pub glow: f32,
    /// Strömung in m/s nach rechts
    pub flow: f32,
}
impl Default for PoolDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            area: [0.0; 4],
            layer: String::new(),
            order: 50.0,
            color: [0.10, 0.34, 0.42],
            deep: [0.01, 0.05, 0.10],
            clear: 4.0,
            waves: 0.04,
            foam: [0.55, 0.85, 0.9],
            reflect: 0.45,
            glow: 0.0,
            flow: 0.0,
        }
    }
}
impl PoolDesc {
    pub fn check(&self) -> Result<()> {
        let [a, b, c, d] = self.area;
        ensure!(c > a && d > b, "pool.area is [left, bottom, right, top], each side has to be larger");
        ensure!(self.clear > 0.0, "pool.clear is a distance in metres and has to be larger than 0");
        Ok(())
    }
}

/// Federn je Meter
const PER: f32 = 8.0;
/// So viele hat ein Becken höchstens
const MOST: usize = 4096;

/// Ein Becken in Bewegung
#[derive(Clone, Debug)]
pub struct Pool {
    pub desc: PoolDesc,
    /// Abstand vom Spiegel in Ruhe, in Metern, von links nach rechts
    pub heights: Vec<f32>,
    speed: Vec<f32>,
}
impl Pool {
    pub fn new(d: &PoolDesc) -> Self {
        let n = (((d.area[2] - d.area[0]) * PER).ceil() as usize + 1).clamp(2, MOST);
        Self { desc: d.clone(), heights: vec![0.0; n], speed: vec![0.0; n] }
    }
    fn slot(&self, x: f32) -> f32 {
        let [a, _, c, _] = self.desc.area;
        (x - a) / (c - a) * (self.heights.len() - 1) as f32
    }
    /// Höhe des Spiegels an dieser Stelle, None neben dem Becken
    pub fn top(&self, x: f32) -> Option<f32> {
        let s = self.slot(x);
        let n = self.heights.len();
        if s < 0.0 || s > (n - 1) as f32 {
            return None;
        }
        let (i, k) = ((s as usize).min(n - 2), s.fract());
        Some(self.desc.area[3] + self.heights[i] * (1.0 - k) + self.heights[i + 1] * k)
    }
    /// So tief unter Wasser ist diese Stelle, 0 = nicht. Was auf dem Grund liegt, steckt oft ein Haar tiefer als der Rand
    pub fn depth(&self, p: Vec2) -> f32 {
        if p.y < self.desc.area[1] - 0.1 {
            return 0.0;
        }
        self.top(p.x).map_or(0.0, |t| (t - p.y).max(0.0))
    }
    /// Etwas `wide` Meter Breites bewegt das Wasser hier mit diesem Tempo
    pub fn splash(&mut self, x: f32, wide: f32, vel: f32) {
        let (a, b) = (self.slot(x - wide * 0.5), self.slot(x + wide * 0.5));
        let mid = (a + b) * 0.5;
        let half = ((b - a) * 0.5).max(1.0);
        for i in (a.floor().max(0.0) as usize)..=(b.ceil().max(0.0) as usize).min(self.speed.len() - 1) {
            let k = 1.0 - ((i as f32 - mid) / (half + 1.0)).abs();
            self.speed[i] += vel * k.max(0.0);
        }
    }
    pub fn step(&mut self, dt: f32) {
        if self.is_still() {
            return;
        }
        // Kleine Schritte, sonst schaukelt es sich bei wenigen Bildern je Sekunde auf
        let n = (dt * 120.0).ceil().clamp(1.0, 8.0);
        let dt = dt / n;
        for _ in 0..n as usize {
            let h = &self.heights;
            let last = h.len() - 1;
            for (i, v) in self.speed.iter_mut().enumerate() {
                let (l, r) = (h[i.saturating_sub(1)], h[(i + 1).min(last)]);
                let pull = (l + r - 2.0 * h[i]) * 900.0 - h[i] * 14.0;
                *v = (*v + pull * dt) * (1.0 - 1.4 * dt);
            }
            for (h, v) in self.heights.iter_mut().zip(&self.speed) {
                *h = (*h + v * dt).clamp(-0.8, 0.8);
            }
        }
    }
    fn is_still(&self) -> bool {
        self.heights.iter().chain(&self.speed).all(|v| v.abs() < 1e-4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_splash_spreads_and_calms_down() {
        let mut p = Pool::new(&PoolDesc { area: [0.0, 0.0, 10.0, 2.0], ..Default::default() });
        assert_eq!(p.depth(Vec2::new(5.0, 0.5)), 1.5);
        assert_eq!(p.depth(Vec2::new(11.0, 0.5)), 0.0);
        assert!(p.depth(Vec2::new(5.0, -0.001)) > 2.0 && p.depth(Vec2::new(5.0, -0.5)) == 0.0);
        p.splash(5.0, 1.0, -4.0);
        let mut far = 0.0f32;
        for _ in 0..60 {
            p.step(1.0 / 60.0);
            far = far.max((p.top(8.0).unwrap() - 2.0).abs());
        }
        assert!(far > 0.005, "{far}");
        (0..1200).for_each(|_| p.step(1.0 / 60.0));
        assert!(p.heights.iter().all(|h| h.abs() < 0.01));
    }
}
