//! Luft: Wind, Stoff, Gleiten. Alles ist Rauschen, dem ein Filter eine Stimme gibt.
use super::{Moving, PART, Synth, Values};
use crate::dsp::{Noise, Shape, Slow};

/// Wind: Kraft, Tonhöhe, Böigkeit, Heulen
pub struct Wind {
    v: Values,
    r: Noise,
    gust: [Slow; 3],
    band: [Moving; 3],
    low: Moving,
    /// Geglättete Kraft
    k: f32,
    pink: f32,
}
impl Wind {
    pub fn new(seed: u32, v: Values) -> Self {
        let mut r = Noise::new(seed);
        Self {
            v,
            gust: [Slow::new(0.35, &mut r), Slow::new(0.9, &mut r), Slow::new(2.3, &mut r)],
            band: [(0.8, 0), (2.2, 1), (5.5, 2)].map(|(q, _)| Moving::new(Shape::Bandpass, q)),
            low: Moving::new(Shape::Lowpass, 0.8),
            r,
            k: v[0],
            pink: 0.0,
        }
    }
}
impl Synth for Wind {
    fn set(&mut self, v: Values) {
        self.v = v;
    }
    fn fill(&mut self, out: &mut [[f32; 2]]) -> bool {
        let [power, tone, gusty, howl] = self.v;
        for part in out.chunks_mut(PART) {
            self.k += (power - self.k) * 0.002;
            let g = [0, 1, 2].map(|i| self.gust[i].next(part.len(), &mut self.r));
            // Große Böen, darauf kleinere: Kraft und Tonhöhe gehen gemeinsam
            let s = self.k * (1.0 + gusty * (g[0] * 1.2 + g[1] * 0.7 + g[2] * 0.25 - 1.05)).max(0.05);
            let hz = tone * (190.0 + 520.0 * s);
            self.band[0].tune(hz);
            self.band[1].tune(hz * (1.7 + 0.35 * g[1]));
            self.band[2].tune(hz * (2.6 + 0.8 * g[2]));
            self.low.tune(90.0 + 60.0 * s);
            let (body, sing, rumble) = (1.5 * s, 2.3 * s * s * howl, 1.6 * s * s);
            for o in part {
                let x = self.r.white();
                self.pink += (x - self.pink) * 0.22;
                let y = self.band[0].tick(self.pink) * body
                    + self.band[1].tick(x) * body * 0.45
                    + self.band[2].tick(x) * sing
                    + self.low.tick(x) * rumble;
                *o = [y * 0.8; 2];
            }
        }
        true
    }
}

/// Stoff in Bewegung: Tempo, Tonhöhe, Flattern, Schwere
pub struct Cloth {
    v: Values,
    r: Noise,
    flap: [Slow; 2],
    band: [Moving; 2],
    k: f32,
}
impl Cloth {
    pub fn new(seed: u32, v: Values) -> Self {
        let mut r = Noise::new(seed);
        let band = [Moving::new(Shape::Bandpass, 0.7), Moving::new(Shape::Bandpass, 1.1)];
        Self { v, flap: [Slow::new(9.0, &mut r), Slow::new(26.0, &mut r)], band, r, k: 0.0 }
    }
}
impl Synth for Cloth {
    fn set(&mut self, v: Values) {
        self.v = v;
    }
    fn fill(&mut self, out: &mut [[f32; 2]]) -> bool {
        let [speed, tone, flutter, heavy] = self.v;
        for part in out.chunks_mut(PART) {
            self.k += (speed - self.k) * 0.02;
            let (a, b) = (self.flap[0].next(part.len(), &mut self.r), self.flap[1].next(part.len(), &mut self.r));
            let env = self.k.powf(1.5) * (1.0 - flutter + flutter * 2.0 * (a * a + b * b * 0.8));
            let hz = tone * (1500.0 - 900.0 * heavy) * (0.7 + 0.6 * self.k + 0.3 * a);
            self.band[0].tune(hz);
            self.band[1].tune(hz * 2.7);
            for o in part {
                let x = self.r.white();
                let y = self.band[0].tick(x) * 0.75 + self.band[1].tick(x) * (0.4 - 0.25 * heavy);
                *o = [y * env * 0.7; 2];
            }
        }
        true
    }
}

/// Etwas gleitet über den Boden: Tempo, Tonhöhe, Rauheit, Härte
pub struct Slide {
    v: Values,
    r: Noise,
    grit: Slow,
    band: [Moving; 2],
    k: f32,
    tick: f32,
}
impl Slide {
    pub fn new(seed: u32, v: Values) -> Self {
        let mut r = Noise::new(seed);
        let band = [Moving::new(Shape::Bandpass, 1.0), Moving::new(Shape::Bandpass, 3.0)];
        Self { v, grit: Slow::new(40.0, &mut r), band, r, k: 0.0, tick: 0.0 }
    }
}
impl Synth for Slide {
    fn set(&mut self, v: Values) {
        self.v = v;
    }
    fn fill(&mut self, out: &mut [[f32; 2]]) -> bool {
        let [speed, tone, rough, hard] = self.v;
        for part in out.chunks_mut(PART) {
            self.k += (speed - self.k) * 0.03;
            let g = self.grit.next(part.len(), &mut self.r);
            let env = self.k * (1.0 - rough * 0.8 + rough * 1.6 * g * g);
            self.band[0].tune(tone * (260.0 + 900.0 * self.k * (0.6 + hard)));
            self.band[1].tune(tone * (900.0 + 3800.0 * self.k * (0.4 + hard)));
            let rate = rough * self.k * 0.012;
            for o in part {
                // Einzelne Körner springen aus dem Weg
                if self.r.unit() < rate {
                    self.tick = self.r.range(-1.0, 1.0) * 6.0;
                }
                let x = self.r.white() + self.tick;
                self.tick *= 0.7;
                let y = self.band[0].tick(x) * 0.8 + self.band[1].tick(x) * (0.25 + 0.6 * hard);
                *o = [y * env * 0.55; 2];
            }
        }
        true
    }
}
