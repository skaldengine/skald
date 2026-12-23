//! Feuer: Rauschen der Flammen, tiefes Lodern und das Knistern von Holz.
use super::{Moving, PART, Synth, Values};
use crate::{
    RATE,
    dsp::{Noise, Shape, Slow},
};

/// So viele Knackser klingen zugleich
const CRACKS: usize = 6;

#[derive(Clone, Copy, Default)]
struct Crack {
    env: f32,
    fall: f32,
    /// Resonanz
    y: [f32; 2],
    c: [f32; 2],
}
/// Kraft, Tonhöhe, Knistern, Größe
pub struct Fire {
    v: Values,
    r: Noise,
    lap: [Slow; 3],
    low: Moving,
    body: Moving,
    hiss: Moving,
    cracks: [Crack; CRACKS],
    next: usize,
    k: f32,
}
impl Fire {
    pub fn new(seed: u32, v: Values) -> Self {
        let mut r = Noise::new(seed);
        Self {
            v,
            lap: [Slow::new(2.2, &mut r), Slow::new(7.0, &mut r), Slow::new(0.4, &mut r)],
            low: Moving::new(Shape::Lowpass, 0.9),
            body: Moving::new(Shape::Bandpass, 0.6),
            hiss: Moving::new(Shape::Highpass, 0.7),
            cracks: Default::default(),
            next: 0,
            r,
            k: v[0],
        }
    }
    fn crack(&mut self, tone: f32) {
        // Wenige laute, viele leise
        let loud = self.r.unit().powi(5) * 1.1 + 0.03;
        let (big, u) = (self.r.unit() < 0.12, self.r.unit());
        let hz = tone * if big { 500.0 + 900.0 * u } else { 1800.0 + 7000.0 * u * u };
        let ring = 0.985 - 0.045 * self.r.unit();
        let c = [2.0 * ring * (std::f32::consts::TAU * hz / RATE as f32).cos(), -ring * ring];
        let fall = (-1.0 / (RATE as f32 * self.r.range(0.0006, if big { 0.012 } else { 0.004 }))).exp();
        self.cracks[self.next] = Crack { env: loud, fall, y: [0.0; 2], c };
        self.next = (self.next + 1) % CRACKS;
    }
}
impl Synth for Fire {
    fn set(&mut self, v: Values) {
        self.v = v;
    }
    fn fill(&mut self, out: &mut [[f32; 2]]) -> bool {
        let [power, tone, crackle, size] = self.v;
        for part in out.chunks_mut(PART) {
            self.k += (power - self.k) * 0.003;
            let l = [0, 1, 2].map(|i| self.lap[i].next(part.len(), &mut self.r));
            let flame = self.k * (0.45 + 0.5 * l[0] + 0.45 * l[1] * l[1]);
            self.low.tune(tone * (150.0 - 70.0 * size));
            self.body.tune(tone * (380.0 + 500.0 * flame) * (1.3 - 0.6 * size));
            self.hiss.tune(tone * 3200.0);
            // Knistern kommt in Schüben
            let rate = crackle * (0.3 + 0.7 * self.k) * (0.1 + 2.2 * l[2].powi(3)) * 26.0 / RATE as f32;
            for o in part {
                if self.r.unit() < rate {
                    self.crack(tone);
                }
                let x = self.r.white();
                let mut y = self.low.tick(x) * flame * (1.6 + 3.4 * size)
                    + self.body.tick(x) * flame * 0.5
                    + self.hiss.tick(x) * (0.012 + 0.03 * flame) * self.k;
                for c in &mut self.cracks {
                    if c.env > 1e-4 {
                        let s = self.r.white() * c.env + c.c[0] * c.y[0] + c.c[1] * c.y[1];
                        c.y = [s, c.y[0]];
                        c.env *= c.fall;
                        y += s * 0.16;
                    }
                }
                *o = [y * 0.8; 2];
            }
        }
        true
    }
}
