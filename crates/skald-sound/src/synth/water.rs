//! Wasser: Blasen, die unter der Oberfläche klingen (nach van den Doel, „Physically based models for liquid
//! sounds“), dazu das Rauschen vieler kleiner Tropfen.
use super::{Moving, PART, Synth, Values};
use crate::{
    RATE,
    dsp::{Noise, Shape, Slow},
};
use std::f32::consts::TAU;

const BUBBLES: usize = 40;

#[derive(Clone, Copy, Default)]
struct Bubble {
    phase: f32,
    step: f32,
    rise: f32,
    env: f32,
    fall: f32,
    begin: f32,
}
struct Swarm {
    all: [Bubble; BUBBLES],
    next: usize,
}
impl Swarm {
    fn new() -> Self {
        Self { all: [Bubble::default(); BUBBLES], next: 0 }
    }
    /// Blase mit dem Halbmesser `r` in mm
    fn add(&mut self, r: f32, loud: f32, noise: &mut Noise) {
        let r = r.max(0.3) * 0.001;
        let (hz, damp) = (3.0 / r, 0.13 / r + 0.0072 * r.powf(-1.5));
        // Steigt sie auf, wird ihr Ton höher. Das macht den Klang erst nass
        let rise = damp * noise.range(0.0, 0.12) * if noise.unit() < 0.4 { 1.0 } else { 0.1 };
        self.all[self.next] = Bubble {
            phase: 0.0,
            step: hz * TAU / RATE as f32,
            rise: rise / RATE as f32,
            env: loud,
            fall: (-damp / RATE as f32).exp(),
            begin: 0.0,
        };
        self.next = (self.next + 1) % BUBBLES;
    }
    #[inline]
    fn tick(&mut self) -> f32 {
        let mut y = 0.0;
        for b in &mut self.all {
            if b.env > 2e-4 {
                b.begin = (b.begin + 0.03).min(1.0);
                y += b.phase.sin() * b.env * b.begin;
                b.phase += b.step;
                b.step *= 1.0 + b.rise;
                b.env *= b.fall;
                if b.phase > TAU {
                    b.phase -= TAU;
                }
            }
        }
        y
    }
}
/// Bach: Kraft, Tonhöhe, Blasen, Tiefe
pub struct Brook {
    v: Values,
    r: Noise,
    s: Swarm,
    flow: [Slow; 2],
    band: [Moving; 2],
}
impl Brook {
    pub fn new(seed: u32, v: Values) -> Self {
        let mut r = Noise::new(seed);
        let band = [Moving::new(Shape::Bandpass, 0.7), Moving::new(Shape::Highpass, 0.7)];
        Self { v, s: Swarm::new(), flow: [Slow::new(1.7, &mut r), Slow::new(6.0, &mut r)], band, r }
    }
}
impl Synth for Brook {
    fn set(&mut self, v: Values) {
        self.v = v;
    }
    fn fill(&mut self, out: &mut [[f32; 2]]) -> bool {
        let [power, tone, bubbly, deep] = self.v;
        for part in out.chunks_mut(PART) {
            let a = self.flow[0].next(part.len(), &mut self.r);
            let b = self.flow[1].next(part.len(), &mut self.r);
            let rate = (40.0 + 420.0 * bubbly) * (0.3 + power) * (0.4 + a + 0.8 * b * b) / RATE as f32;
            self.band[0].tune(tone * (520.0 + 500.0 * a - 200.0 * deep));
            self.band[1].tune(tone * 3000.0);
            let wash = power * (0.5 + 0.5 * b);
            for o in part {
                if self.r.unit() < rate {
                    let u = self.r.unit();
                    let size = (1.0 + (3.0 + 5.0 * deep) * u * u * u) / tone;
                    let loud = 0.16 * self.r.unit().powi(2) * (size / 2.0).min(1.4);
                    self.s.add(size, loud, &mut self.r);
                }
                let x = self.r.white();
                let y = self.s.tick() * (0.5 + power) + self.band[0].tick(x) * 0.16 * wash;
                *o = [(y + self.band[1].tick(x) * 0.012 * wash) * 1.2; 2];
            }
        }
        true
    }
}
/// Wasserfall: Kraft, Tonhöhe, Gischt, Größe
pub struct Fall {
    v: Values,
    r: Noise,
    s: Swarm,
    flow: [Slow; 3],
    band: [Moving; 4],
}
impl Fall {
    pub fn new(seed: u32, v: Values) -> Self {
        let mut r = Noise::new(seed);
        let flow = [Slow::new(0.8, &mut r), Slow::new(3.1, &mut r), Slow::new(11.0, &mut r)];
        let band = [
            Moving::new(Shape::Lowpass, 0.9),
            Moving::new(Shape::Bandpass, 0.5),
            Moving::new(Shape::Bandpass, 0.6),
            Moving::new(Shape::Highpass, 0.6),
        ];
        Self { v, s: Swarm::new(), flow, band, r }
    }
}
impl Synth for Fall {
    fn set(&mut self, v: Values) {
        self.v = v;
    }
    fn fill(&mut self, out: &mut [[f32; 2]]) -> bool {
        let [power, tone, spray, size] = self.v;
        for part in out.chunks_mut(PART) {
            let f = [0, 1, 2].map(|i| self.flow[i].next(part.len(), &mut self.r));
            self.band[0].tune(tone * (170.0 - 80.0 * size));
            self.band[1].tune(tone * (430.0 + 160.0 * f[0] - 150.0 * size));
            self.band[2].tune(tone * (1300.0 + 500.0 * f[1]));
            self.band[3].tune(tone * 3800.0);
            let g = [
                (0.6 + 1.5 * size) * (0.7 + 0.6 * f[0]),
                0.75 * (0.75 + 0.5 * f[1]),
                0.34 * (0.7 + 0.6 * f[2]),
                0.05 + 0.13 * spray * (0.6 + 0.8 * f[2]),
            ];
            let rate = 900.0 * power / RATE as f32;
            for o in part {
                if self.r.unit() < rate {
                    let size = 1.2 + 7.0 * self.r.unit().powi(3);
                    let loud = 0.07 * self.r.unit();
                    self.s.add(size / tone, loud, &mut self.r);
                }
                let (x, w) = (self.r.white(), self.r.white());
                let mut y = self.s.tick();
                for (i, b) in self.band.iter_mut().enumerate() {
                    y += b.tick(if i & 1 == 0 { x } else { w }) * g[i];
                }
                *o = [y * power * 0.55; 2];
            }
        }
        true
    }
}
/// Regen: Stärke, Tonhöhe, Tropfen, Untergrund (0 = weich, 1 = hart)
pub struct Rain {
    v: Values,
    r: Noise,
    s: Swarm,
    gust: Slow,
    band: [Moving; 2],
    hit: f32,
    z: f32,
}
impl Rain {
    pub fn new(seed: u32, v: Values) -> Self {
        let mut r = Noise::new(seed);
        let band = [Moving::new(Shape::Bandpass, 0.4), Moving::new(Shape::Highpass, 0.6)];
        Self { v, s: Swarm::new(), gust: Slow::new(0.6, &mut r), band, r, hit: 0.0, z: 0.0 }
    }
}
impl Synth for Rain {
    fn set(&mut self, v: Values) {
        self.v = v;
    }
    fn fill(&mut self, out: &mut [[f32; 2]]) -> bool {
        let [power, tone, drops, hard] = self.v;
        for part in out.chunks_mut(PART) {
            let g = 0.75 + 0.5 * self.gust.next(part.len(), &mut self.r);
            self.band[0].tune(tone * (1500.0 + 1800.0 * hard));
            self.band[1].tune(tone * 5000.0);
            let (rate, wet) = (power * drops * 900.0 / RATE as f32, power * drops * 60.0 / RATE as f32);
            for o in part {
                if self.r.unit() < rate {
                    self.hit = self.r.unit().powi(4) * 2.2;
                }
                if self.r.unit() < wet {
                    let (size, loud) = (self.r.range(0.7, 2.6), 0.05 * self.r.unit());
                    self.s.add(size, loud, &mut self.r);
                }
                let x = self.r.white();
                self.z += (self.hit * x - self.z) * (0.25 + 0.7 * hard);
                self.hit *= 0.93;
                let wash = self.band[0].tick(x) * 0.16 + self.band[1].tick(x) * 0.07;
                *o = [(wash * power * g + self.z * 0.3 + self.s.tick()) * 1.3; 2];
            }
        }
        true
    }
}
