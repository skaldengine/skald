use skald_sound::{
    RATE,
    dsp::{Biquad, Coef, Shape},
};
use std::f32::consts::TAU;

pub const HZ: f32 = RATE as f32;
const PART: usize = 32;

#[derive(Clone, Debug)]
pub struct Buf {
    pub x: Vec<f32>,
    pub time: f32,
    pub pitch: f32,
}
impl Buf {
    pub fn new(x: Vec<f32>, time: f32, pitch: f32) -> Self {
        Self { x, time, pitch }
    }
    fn filter(mut self, s: Shape, hz: f32, q: f32, db: f32) -> Self {
        Biquad::default().run(&Coef::new(s, hz * self.pitch, q, db), &mut self.x);
        self
    }
    pub fn low(self, hz: f32) -> Self {
        self.filter(Shape::Lowpass, hz, 0.707, 0.0)
    }
    pub fn high(self, hz: f32) -> Self {
        self.filter(Shape::Highpass, hz, 0.707, 0.0)
    }
    pub fn band(self, hz: f32, q: f32) -> Self {
        self.filter(Shape::Bandpass, hz, q, 0.0)
    }
    pub fn peak(self, hz: f32, q: f32, db: f32) -> Self {
        self.filter(Shape::Peak, hz, q, db)
    }
    pub fn bright(mut self, db: f32) -> Self {
        Biquad::default().run(&Coef::new(Shape::High, 2500.0, 0.707, db), &mut self.x);
        self
    }
    pub fn sweep(mut self, s: Shape, q: f32, hz: impl Fn(f32) -> f32) -> Self {
        let (mut z, time, pitch) = (Biquad::default(), self.time, self.pitch);
        for (i, part) in self.x.chunks_mut(PART).enumerate() {
            let t = (i * PART) as f32 / HZ / time;
            z.run(&Coef::new(s, hz(t) * pitch, q, 0.0), part);
        }
        self
    }
    pub fn env(mut self, f: impl Fn(f32) -> f32) -> Self {
        let k = 1.0 / (HZ * self.time);
        self.x.iter_mut().enumerate().for_each(|(i, x)| *x *= f(i as f32 * k));
        self
    }
    pub fn drive(mut self, k: f32) -> Self {
        let top = self.top().max(1e-9);
        self.x.iter_mut().for_each(|x| *x = (*x / top * k).tanh());
        self
    }
    pub fn top(&self) -> f32 {
        self.x.iter().fold(0.0, |m, x| m.max(x.abs()))
    }
    pub fn lay(&mut self, at: f32, gain: f32, b: Self) {
        let top = b.top();
        if top < 1e-9 {
            return;
        }
        let (g, from) = (gain / top, (at.max(0.0) * self.time * HZ) as usize);
        if self.x.len() < from + b.x.len() {
            self.x.resize(from + b.x.len(), 0.0);
        }
        self.x[from..].iter_mut().zip(&b.x).for_each(|(o, x)| *o += x * g);
    }
}

pub fn hit(t: f32, a: f32, d: f32) -> f32 {
    (t / a.max(1e-5)).min(1.0) * (-(t - a).max(0.0) / d).exp()
}
pub fn bump(t: f32, mid: f32, wide: f32) -> f32 {
    (-((t - mid) / wide).powi(2)).exp()
}
pub fn hold(t: f32, a: f32, b: f32, end: f32) -> f32 {
    soft((t / a).clamp(0.0, 1.0)) * soft(((end - t) / b).clamp(0.0, 1.0))
}
pub fn soft(k: f32) -> f32 {
    k * k * (3.0 - 2.0 * k)
}
pub fn sine(p: f32) -> f32 {
    (p * TAU).sin()
}
pub fn saw(p: f32, step: f32) -> f32 {
    let round = |p: f32| {
        if p < step {
            let k = p / step;
            2.0 * k - k * k - 1.0
        } else if p > 1.0 - step {
            let k = (p - 1.0) / step;
            k * k + 2.0 * k + 1.0
        } else {
            0.0
        }
    };
    2.0 * p - 1.0 - round(p)
}
