use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

pub const TRAINS: usize = 32;
const G: f32 = 9.81;
const SHARP: f32 = 0.85;

#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct SwellDesc {
    pub height: f32,
    pub length: f32,
    pub dir: f32,
    pub spread: f32,
}
impl Default for SwellDesc {
    fn default() -> Self {
        Self { height: 0.0, length: 40.0, dir: 0.0, spread: 0.35 }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default)]
pub struct Train {
    pub k: [f32; 2],
    pub amp: f32,
    pub shift: f32,
}
#[derive(Clone, Debug, Default)]
pub struct Swell {
    trains: Vec<(Train, f64)>,
    pub now: Vec<Train>,
    pub gain: f32,
}
impl Swell {
    pub fn new(d: &SwellDesc) -> Option<Self> {
        (d.height > 0.0 && d.length > 0.0).then(|| {
            let trains = trains(d);
            let now = trains.iter().map(|t| t.0).collect();
            Self { trains, now, gain: 1.0 }
        })
    }
    pub fn at_time(&mut self, t: f32) {
        for (now, (t0, omega)) in self.now.iter_mut().zip(&self.trains) {
            now.amp = t0.amp * self.gain;
            now.shift = ((t0.shift as f64 - omega * t as f64) % std::f64::consts::TAU) as f32;
        }
    }
    pub fn offset(&self, p: Vec2) -> Vec3 {
        let mut o = Vec3::ZERO;
        for t in &self.now {
            let k = Vec2::from(t.k);
            let (s, c) = (k.dot(p) + t.shift).sin_cos();
            let side = k / k.length() * (-s * t.amp * SHARP);
            o += Vec3::new(side.x, c * t.amp, side.y);
        }
        o
    }
    pub fn at(&self, p: Vec2) -> (f32, Vec3) {
        let mut q = p;
        for _ in 0..3 {
            let o = self.offset(q);
            q = p - Vec2::new(o.x, o.z);
        }
        (self.offset(q).y, self.speed(q))
    }
    fn speed(&self, p: Vec2) -> Vec3 {
        let mut v = Vec3::ZERO;
        for t in &self.now {
            let k = Vec2::from(t.k);
            let l = k.length();
            let (s, c) = (k.dot(p) + t.shift).sin_cos();
            let a = t.amp * (G * l).sqrt();
            v += Vec3::new(k.x / l * c * a, s * a, k.y / l * c * a);
        }
        v
    }
}

fn trains(d: &SwellDesc) -> Vec<(Train, f64)> {
    let mut x = 0x51f1_5e5du32;
    let mut rnd = || {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        (x >> 8) as f32 / 16_777_216.0
    };
    let mut out = vec![];
    let mut sum = 0.0;
    for i in 0..TRAINS {
        let f = (i as f32 + rnd()) / TRAINS as f32;
        let ratio = 0.72 * (2.3f32 / 0.72).powf(f);
        let sigma = if ratio <= 1.0 { 0.07 } else { 0.09 };
        let peak = 3.3f32.powf((-(ratio - 1.0).powi(2) / (2.0 * sigma * sigma)).exp());
        let power = ratio.powi(-4) * (-1.25 * ratio.powi(-4)).exp() * peak;
        let len = d.length / (ratio * ratio);
        let side = (rnd() + rnd() + rnd() - 1.5) / 1.5;
        let turn = d.dir.to_radians() + side * d.spread * 1.4 * (0.4 + 0.6 * ratio.min(2.0));
        let l = TAU / len;
        let amp = (power * (0.35 + rnd())).sqrt();
        sum += amp * amp * 0.5;
        out.push((
            Train { k: [turn.cos() * l, turn.sin() * l], amp, shift: rnd() * TAU },
            (G as f64 * l as f64).sqrt(),
        ));
    }
    let scale = d.height / 4.0 / sum.sqrt();
    let steep: f32 = out.iter().map(|t| t.0.amp * scale * Vec2::from(t.0.k).length()).sum();
    let scale = scale * (1.9 / steep.max(1e-6)).min(1.0);
    out.iter_mut().for_each(|t| t.0.amp *= scale);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn swell_has_the_wanted_height_and_travels() {
        let mut s = Swell::new(&SwellDesc { height: 2.0, length: 60.0, ..Default::default() }).unwrap();
        let mut sum = 0.0;
        for k in 0..4000 {
            s.at_time(k as f32 * 3.7);
            sum += s.offset(Vec2::new(k as f32 * 13.0, k as f32 * -7.0)).y.powi(2);
        }
        let height = 4.0 * (sum / 4000.0).sqrt();
        assert!((1.5..2.5).contains(&height), "{height}");
        let o = s.offset(Vec2::new(5.0, 9.0));
        let (y, _) = s.at(Vec2::new(5.0 + o.x, 9.0 + o.z));
        assert!((y - o.y).abs() < 0.05, "{y} {}", o.y);
        assert!(Swell::new(&SwellDesc::default()).is_none());
    }
}
