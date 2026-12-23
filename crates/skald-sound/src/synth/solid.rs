//! Feste Körper: Ein Schlag regt Eigentöne an, die je nach Material verschieden schnell verklingen (Modalsynthese).
use super::{Synth, Values};
use crate::{
    RATE,
    dsp::{Noise, Slow},
};
use std::f32::consts::TAU;

const MODES: usize = 14;

/// Eigentöne eines Materials
pub struct Matter {
    /// Tiefster Ton in Hz und Verhältnisse der anderen
    base: f32,
    ratio: [f32; MODES],
    /// Verklingen des tiefsten Tons (s), und um wie viel schneller hohe Töne vergehen
    ring: f32,
    loss: f32,
    /// Anteil des trockenen Aufschlags
    thud: f32,
}
pub static WOOD: Matter = Matter {
    base: 185.0,
    ratio: [1.0, 1.83, 2.41, 3.27, 4.13, 5.4, 6.8, 7.9, 9.7, 11.3, 13.1, 15.7, 18.9, 22.3],
    ring: 0.085,
    loss: 0.55,
    thud: 0.5,
};
pub static STONE: Matter = Matter {
    base: 420.0,
    ratio: [1.0, 1.47, 2.09, 2.56, 3.39, 4.08, 4.93, 5.77, 7.12, 8.6, 10.3, 12.4, 14.9, 17.7],
    ring: 0.035,
    loss: 0.35,
    thud: 0.9,
};
pub static METAL: Matter = Matter {
    base: 610.0,
    ratio: [1.0, 1.52, 2.37, 2.71, 3.86, 4.62, 5.53, 6.31, 7.94, 9.17, 11.2, 12.9, 14.3, 16.8],
    ring: 1.3,
    loss: 0.75,
    thud: 0.25,
};
pub static GLASS: Matter = Matter {
    base: 1450.0,
    ratio: [1.0, 1.61, 2.32, 2.88, 3.71, 4.25, 5.12, 5.9, 6.6, 7.4, 8.3, 9.2, 10.1, 11.4],
    ring: 0.42,
    loss: 0.6,
    thud: 0.15,
};

#[derive(Clone, Copy, Default)]
struct Mode {
    c: [f32; 2],
    gain: f32,
    y: [f32; 2],
}
impl Mode {
    fn new(hz: f32, secs: f32, gain: f32) -> Self {
        let r = (-1.0 / (secs.max(0.001) * RATE as f32)).exp();
        let w = TAU * hz.min(20000.0) / RATE as f32;
        // Unabhängig von Tonhöhe und Dauer gleich laut
        Self { c: [2.0 * r * w.cos(), -r * r], gain: gain * w.sin(), y: [0.0; 2] }
    }
    #[inline]
    fn tick(&mut self, x: f32) -> f32 {
        let s = x * self.gain + self.c[0] * self.y[0] + self.c[1] * self.y[1];
        self.y = [s, self.y[0]];
        s
    }
}
/// Nie zwei gleiche Schläge: Jeder trifft eine andere Stelle und regt andere Töne an
fn modes(m: &Matter, tone: f32, damp: f32, r: &mut Noise) -> [Mode; MODES] {
    let at = r.range(0.12, 0.47);
    std::array::from_fn(|i| {
        let hz = m.base * tone * m.ratio[i] * r.range(0.988, 1.012);
        let secs = m.ring * damp / m.ratio[i].powf(m.loss) * r.range(0.8, 1.2);
        let place = (std::f32::consts::PI * (i + 1) as f32 * at).sin().abs();
        Mode::new(hz, secs, place / (1.0 + i as f32 * 0.16))
    })
}
/// Schlag: Wucht, Tonhöhe, Nachklingen, Härte
pub struct Strike {
    m: [Mode; MODES],
    r: Noise,
    env: f32,
    fall: f32,
    soft: f32,
    z: f32,
    thud: f32,
    loud: f32,
    left: usize,
}
impl Strike {
    pub fn new(seed: u32, v: Values, m: &Matter) -> Self {
        let mut r = Noise::new(seed);
        let [power, tone, ring, hard] = v;
        let damp = 0.35 + 1.3 * ring;
        Self {
            m: modes(m, tone, damp, &mut r),
            env: 1.0,
            // Hart heißt kurz: Der Schlag enthält dann mehr Höhen
            fall: (-1.0 / (RATE as f32 * (0.0035 - 0.0029 * hard.min(1.0)))).exp(),
            soft: 0.04 + 0.7 * hard * (0.4 + 0.6 * power),
            z: 0.0,
            thud: m.thud,
            loud: 0.027 + 0.15 * power * power,
            left: (RATE as f32 * (m.ring * damp * 6.0).clamp(0.12, 6.0)) as usize,
            r,
        }
    }
}
impl Synth for Strike {
    fn set(&mut self, _: Values) {}
    fn fill(&mut self, out: &mut [[f32; 2]]) -> bool {
        for o in out {
            let x = if self.env > 1e-4 { self.r.white() * 0.5 + 0.5 } else { 0.0 } * self.env;
            self.env *= self.fall;
            self.z += (x - self.z) * self.soft;
            let y = self.m.iter_mut().map(|m| m.tick(self.z)).sum::<f32>();
            *o = [(y * 0.3 + self.z * self.thud) * self.loud; 2];
            self.left = self.left.saturating_sub(1);
        }
        self.left > 0
    }
}
/// Rüstung und Behang: Bewegung, Tonhöhe, Zahl der Teile, Schwere
pub struct Armour {
    v: Values,
    r: Noise,
    m: [[Mode; 4]; 5],
    k: f32,
    hit: [f32; 5],
    cloth: f32,
}
impl Armour {
    pub fn new(seed: u32, v: Values) -> Self {
        let mut r = Noise::new(seed);
        let m = std::array::from_fn(|i| {
            let base = v[1] * (3900.0 - 2300.0 * v[3]) * (1.0 + i as f32 * 0.31) * r.range(0.9, 1.1);
            std::array::from_fn(|j| {
                let hz = base * [1.0, 1.53, 2.27, 3.02][j] * r.range(0.98, 1.02);
                Mode::new(hz, (0.05 + 0.06 * v[3]) / (1.0 + j as f32 * 0.5), 1.0 / (1.0 + j as f32 * 0.4))
            })
        });
        Self { v, r, m, k: 0.0, hit: [0.0; 5], cloth: 0.0 }
    }
}
impl Synth for Armour {
    fn set(&mut self, v: Values) {
        self.v = v;
    }
    fn fill(&mut self, out: &mut [[f32; 2]]) -> bool {
        let [speed, _, parts, _] = self.v;
        for o in out {
            self.k += (speed - self.k) * 0.0008;
            if self.r.unit() < self.k * (6.0 + 50.0 * parts) / RATE as f32 {
                let i = (self.r.unit() * 4.99) as usize;
                self.hit[i] = self.r.unit().powi(2) * (0.25 + 0.75 * self.k);
            }
            let mut y = 0.0;
            for (m, h) in self.m.iter_mut().zip(&mut self.hit) {
                let x = *h * self.r.white();
                *h *= 0.93;
                y += m.iter_mut().map(|m| m.tick(x)).sum::<f32>();
            }
            self.cloth += (self.r.white() - self.cloth) * 0.2;
            *o = [y * 0.28 + self.cloth * self.k * self.k * 0.05; 2];
        }
        true
    }
}
/// Etwas Schweres rollt: Tempo, Größe (kleiner = tiefer), Unebenheit, Härte
pub struct Roll {
    v: Values,
    r: Noise,
    m: [Mode; MODES],
    bump: Slow,
    k: f32,
    turn: f32,
    low: f32,
    hit: f32,
}
impl Roll {
    pub fn new(seed: u32, v: Values) -> Self {
        let mut r = Noise::new(seed);
        let m = modes(&STONE, v[1] * 0.42, 0.9, &mut r);
        Self { v, bump: Slow::new(14.0, &mut r), r, m, k: 0.0, turn: 0.0, low: 0.0, hit: 0.0 }
    }
}
impl Synth for Roll {
    fn set(&mut self, v: Values) {
        self.v = v;
    }
    fn fill(&mut self, out: &mut [[f32; 2]]) -> bool {
        let [speed, tone, rough, hard] = self.v;
        for o in out {
            self.k += (speed - self.k) * 0.0006;
            // Unrund: Mit jeder Umdrehung kommt dieselbe Stelle wieder
            self.turn = (self.turn + self.k * (0.8 + 3.2 * tone) / RATE as f32).fract();
            let round = 1.0 + 0.55 * (self.turn * TAU).sin() + 0.25 * (self.turn * TAU * 3.0 + 1.0).sin();
            let b = self.bump.next(1, &mut self.r);
            if self.r.unit() < rough * self.k * 90.0 / RATE as f32 {
                self.hit = self.r.unit().powi(3) * (0.4 + self.k);
            }
            let x = (self.r.white() * 0.10 * round * (0.4 + b) + self.hit * self.r.white()) * self.k;
            self.hit *= 0.985;
            self.low += (x - self.low) * (0.03 + 0.35 * hard * self.k);
            let y = self.m.iter_mut().map(|m| m.tick(self.low)).sum::<f32>();
            *o = [y * 0.075 + self.low * 0.2; 2];
        }
        true
    }
}
/// Kurzer, voller Schlag wie eine Startklappe: zum Ausmessen von Räumen
pub struct Clap {
    r: Noise,
    at: usize,
}
impl Clap {
    pub fn new(seed: u32) -> Self {
        Self { r: Noise::new(seed), at: 0 }
    }
}
impl Synth for Clap {
    fn set(&mut self, _: Values) {}
    fn fill(&mut self, out: &mut [[f32; 2]]) -> bool {
        for o in out {
            let t = self.at as f32 / RATE as f32;
            *o = [self.r.white() * (-t / 0.0022).exp(); 2];
            self.at += 1;
        }
        self.at < RATE as usize / 25
    }
}
