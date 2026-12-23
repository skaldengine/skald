//! Reifen: Rollen auf Asphalt, Kreischen beim Rutschen, Knirschen auf losem Boden, Zischen auf nassem.
//! Werte: [Rutschen 0..1, Tempo (1 = 100 km/h), wie lose der Boden ist, Nässe]
use super::{Moving, PART, Synth, Values};
use crate::dsp::{Noise, Shape, Slow};

pub struct Tyre {
    v: Values,
    r: Noise,
    slow: [Slow; 2],
    k: Values,
    /// Gummi haftet und reißt sich los: ein Sägezahn mit unruhiger Tonhöhe
    turn: [f32; 2],
    ring: [Moving; 2],
    road: Moving,
    low: Moving,
    wet: Moving,
    stone: Moving,
    hit: f32,
}
impl Tyre {
    pub fn new(seed: u32, v: Values) -> Self {
        let mut r = Noise::new(seed);
        let band = |q| Moving::new(Shape::Bandpass, q);
        Self {
            v,
            slow: [Slow::new(5.0, &mut r), Slow::new(17.0, &mut r)],
            k: [0.0; 4],
            turn: [0.0, 0.37],
            ring: [band(5.0), band(4.0)],
            road: band(0.7),
            low: Moving::new(Shape::Lowpass, 0.7),
            wet: Moving::new(Shape::Highpass, 0.7),
            stone: band(1.6),
            hit: 0.0,
            r,
        }
    }
}
impl Synth for Tyre {
    fn set(&mut self, v: Values) {
        self.v = v;
    }
    fn fill(&mut self, out: &mut [[f32; 2]]) -> bool {
        for part in out.chunks_mut(PART) {
            let ease = (part.len() as f32 / 48000.0 / 0.035).min(1.0);
            for i in 0..4 {
                self.k[i] += (self.v[i] - self.k[i]) * ease;
            }
            let [slip, speed, loose, wet] = self.k;
            let (a, b) = (self.slow[0].next(part.len(), &mut self.r), self.slow[1].next(part.len(), &mut self.r));
            // Je stärker er rutscht, desto tiefer und rauer
            let hz = (940.0 - 330.0 * slip + 90.0 * speed.min(2.0)) * (0.93 + 0.10 * a + 0.05 * b);
            self.ring[0].tune(hz);
            self.ring[1].tune(hz * 1.52);
            self.road.tune(420.0 + 420.0 * speed.min(2.5));
            self.low.tune(70.0 + 60.0 * speed.min(2.5));
            self.wet.tune(2600.0);
            self.stone.tune(700.0 + 500.0 * a);
            let hard = (1.0 - loose) * (1.0 - 0.85 * wet.min(1.0));
            let squeal = slip.powf(1.3) * hard * (0.55 + 0.6 * a);
            let roll = speed.min(2.5).powf(1.5);
            let pebbles = loose * (0.35 * speed.min(1.5) + slip) * 0.0035 * part.len() as f32 / PART as f32;
            for o in part {
                let x = self.r.white();
                let mut y = 0.0;
                for i in 0..2 {
                    self.turn[i] = (self.turn[i] + hz * [1.0, 1.013][i] * (1.0 + x * 0.05) / 48000.0) % 1.0;
                    y += self.turn[i] - 0.5;
                }
                let saw = y + x * (0.35 + 0.8 * slip);
                let cry = (self.ring[0].tick(saw) * 1.1 + self.ring[1].tick(saw) * 0.45) * squeal;
                if self.r.unit() < pebbles {
                    self.hit = 0.4 + self.r.unit() * 0.9;
                }
                self.hit *= 0.985;
                let gravel = self.stone.tick(x * (self.hit + loose * (0.10 * roll + 0.22 * slip)));
                let tar = self.road.tick(x) * 0.13 * roll * (1.0 - 0.5 * loose) + self.low.tick(x) * 0.30 * roll;
                let hiss = self.wet.tick(x) * 0.16 * wet.min(1.5) * roll;
                *o = [(cry * 0.62 + gravel * 1.1 + tar + hiss) * 0.8; 2];
            }
        }
        true
    }
}
