//! `curve`: wie die Stärke einer Lampe über die Zeit schwankt. Ein Name oder eigene Punkte, die sich wiederholen.
use anyhow::{Result, ensure};
use glam::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(untagged)]
pub enum Curve {
    Named(Named),
    /// `[Sekunde, Faktor]`, nach dem letzten Punkt von vorn
    Points(Vec<[f32; 2]>),
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Named {
    /// Ruhige Flamme, die ab und zu zuckt
    Candle,
    /// Unruhige Flamme, die auch wandert
    Torch,
    /// Leuchtröhre mit Wackelkontakt
    Broken,
    /// Langsames Atmen
    Pulse,
    /// Kurzes Aufblitzen jede Sekunde
    Beacon,
}

impl Curve {
    pub fn check(&self, at: &str) -> Result<()> {
        let Self::Points(p) = self else { return Ok(()) };
        ensure!(p.len() >= 2 && p[0][0] == 0.0, "{at}: curve needs at least two points and starts at second 0");
        ensure!(p.windows(2).all(|w| w[0][0] < w[1][0]), "{at}: the seconds in curve have to rise");
        Ok(())
    }
    /// Faktor für die Stärke zur Zeit `t`. `k`: eigene Zahl jeder Lampe, damit nicht alle im Takt gehen
    pub fn at(&self, t: f32, k: f32) -> f32 {
        match self {
            Self::Points(p) => {
                let t = t.rem_euclid(p[p.len() - 1][0].max(1e-3));
                let i = p.partition_point(|p| p[0] <= t).clamp(1, p.len() - 1);
                let ([a, x], [b, y]) = (p[i - 1], p[i]);
                x + (y - x) * ((t - a) / (b - a)).clamp(0.0, 1.0)
            }
            Self::Named(n) => n.at(t, k),
        }
    }
    /// Wohin die Flamme gerade ausweicht, in Metern
    pub fn sway(&self, t: f32, k: f32) -> Vec3 {
        let a = match self {
            Self::Named(Named::Torch) => 0.035,
            Self::Named(Named::Candle) => 0.004,
            _ => return Vec3::ZERO,
        };
        Vec3::new(noise(t * 5.0, k), noise(t * 6.0, k + 9.0) * 1.3, noise(t * 4.6, k + 5.0)) * a
    }
}
impl Named {
    fn at(self, t: f32, k: f32) -> f32 {
        match self {
            Self::Candle => 1.0 + 0.05 * noise(t * 3.0, k) - 0.35 * smooth(0.55, 0.9, noise(t * 1.3, k + 3.0)),
            Self::Torch => 0.96 + 0.16 * noise(t * 9.0, k) + 0.14 * noise(t * 3.1, k + 2.0),
            Self::Broken => {
                // Die meiste Zeit an, dann ein paar unregelmäßige Aussetzer
                let bad = smooth(0.15, 0.3, noise(t * 0.5, k));
                let buzz = if noise(t * 17.0, k + 7.0) > 0.0 { 1.0 } else { 0.08 };
                1.0 + (buzz - 1.0) * bad
            }
            Self::Pulse => 0.6 + 0.4 * (t * 1.6 + k).sin(),
            Self::Beacon => (1.0 - ((t + k * 0.37).fract() / 0.12)).clamp(0.0, 1.0),
        }
    }
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Weiches Rauschen von -1 bis 1
fn noise(t: f32, k: f32) -> f32 {
    let dice = |i: f32| {
        let x = (i as i32 as u32).wrapping_mul(0x9E37_79B9) ^ k.to_bits().wrapping_mul(0x85EB_CA6B);
        let x = (x ^ x >> 15).wrapping_mul(0x2C1B_3C6D);
        ((x ^ x >> 12) & 0xffff) as f32 / 32767.5 - 1.0
    };
    let i = t.floor();
    dice(i) + (dice(i + 1.0) - dice(i)) * smooth(0.0, 1.0, t - i)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn points_repeat() {
        let c = Curve::Points(vec![[0.0, 0.0], [1.0, 2.0], [4.0, 0.0]]);
        assert_eq!([c.at(0.5, 0.0), c.at(4.5, 7.0), c.at(2.5, 0.0)], [1.0, 1.0, 1.0]);
        assert!(Curve::Points(vec![[0.0, 1.0], [0.0, 2.0]]).check("x").is_err());
    }
    #[test]
    fn named_curves_stay_in_range() {
        for n in [Named::Candle, Named::Torch, Named::Broken, Named::Pulse, Named::Beacon] {
            let c = Curve::Named(n);
            assert!((0..4000).all(|i| (0.0..=1.4).contains(&c.at(i as f32 * 0.05, 3.0))), "{n:?}");
        }
    }
}
