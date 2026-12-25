use glam::Vec3;
use serde::{Deserialize, Serialize};

pub const CHANNELS: usize = 8;

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Speakers {
    #[default]
    Stereo,
    Headphones,
    #[serde(rename = "5.1")]
    Five,
    #[serde(rename = "7.1")]
    Seven,
}
const FIVE: &[(f32, usize)] = &[(-110.0, 4), (-30.0, 0), (0.0, 2), (30.0, 1), (110.0, 5)];
const SEVEN: &[(f32, usize)] = &[(-150.0, 4), (-90.0, 6), (-30.0, 0), (0.0, 2), (30.0, 1), (90.0, 7), (150.0, 5)];

impl Speakers {
    pub fn channels(self) -> usize {
        match self {
            Self::Stereo | Self::Headphones => 2,
            Self::Five => 6,
            Self::Seven => 8,
        }
    }
    pub fn pan(self, dir: Vec3, spread: f32) -> [f32; CHANNELS] {
        let mut g = [0.0; CHANNELS];
        let wide = 1.0 - (1.0 - spread.clamp(0.0, 1.0)) * (1.0 - dir.y.abs().powi(3));
        let ring = match self {
            Self::Five => FIVE,
            Self::Seven => SEVEN,
            _ => {
                let x = dir.x.clamp(-1.0, 1.0) * (1.0 - wide) * 0.92;
                let a = (x + 1.0) * std::f32::consts::FRAC_PI_4;
                (g[0], g[1]) = (a.cos(), a.sin());
                return g;
            }
        };
        let a = dir.x.atan2(-dir.z).to_degrees();
        for (i, (from, c)) in ring.iter().enumerate() {
            let (to, d) = ring[(i + 1) % ring.len()];
            let span = (to - from).rem_euclid(360.0);
            let t = (a - from).rem_euclid(360.0) / span;
            if t <= 1.0 {
                let (s, c2) = (t * std::f32::consts::FRAC_PI_2).sin_cos();
                (g[*c], g[d]) = (c2, s);
                break;
            }
        }
        let even = 1.0 / ring.len() as f32;
        for (_, c) in ring {
            g[*c] = (g[*c] * g[*c] * (1.0 - wide) + even * wide).sqrt();
        }
        g
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn energy_stays_and_sides_fit() {
        for s in [Speakers::Stereo, Speakers::Five, Speakers::Seven] {
            for i in 0..36 {
                let a = (i as f32 * 10.0).to_radians();
                for spread in [0.0, 0.4, 1.0] {
                    let g = s.pan(Vec3::new(a.sin(), 0.0, -a.cos()), spread);
                    let e: f32 = g.iter().map(|x| x * x).sum();
                    assert!((e - 1.0).abs() < 1e-3, "{s:?} {i} {e}");
                }
            }
        }
        let g = Speakers::Seven.pan(Vec3::X, 0.0);
        assert!(g[7] > 0.99);
        assert!(Speakers::Five.pan(Vec3::NEG_Z, 0.0)[2] > 0.99);
        let g = Speakers::Stereo.pan(Vec3::NEG_X, 0.0);
        assert!(g[0] > g[1] * 10.0);
    }
}
