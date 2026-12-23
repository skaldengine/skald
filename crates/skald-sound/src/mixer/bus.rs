//! Ein Bus im Mischpult: Klang formen, zusammendrücken, vor anderen zurückweichen, messen.
use super::{
    BusDesc, BusSet,
    speakers::{CHANNELS, Speakers},
};
use crate::{
    BLOCK, RATE, db,
    dsp::{Biquad, Coef, Shape, Squeezer},
    gain,
};

pub struct Bus {
    pub d: BusDesc,
    pub buf: Box<[[f32; BLOCK]; CHANNELS]>,
    /// Was von hier in den Raum geht
    pub send: Box<[f32; BLOCK]>,
    pub goal: BusSet,
    now: BusSet,
    eq: Vec<(Coef, [Biquad; CHANNELS])>,
    low: (Coef, [Biquad; CHANNELS]),
    low_at: f32,
    squeezer: Squeezer,
    /// Geglättete Leistung und Spitze der Ausgabe
    pub power: f32,
    pub peak: f32,
    ducked: Vec<f32>,
    /// Faktor von hier bis zum Ausgang, im letzten Block
    pub chain: f32,
    out: f32,
}
impl Bus {
    pub fn new(d: BusDesc) -> Self {
        let eq = d.eq.iter().map(|e| (Coef::new(e.kind, e.hz, e.q, e.db), Default::default())).collect();
        Self {
            ducked: vec![0.0; d.duck.len()],
            out: d.gain,
            d,
            buf: Box::new([[0.0; BLOCK]; CHANNELS]),
            send: Box::new([0.0; BLOCK]),
            goal: BusSet::default(),
            now: BusSet::default(),
            eq,
            low: (Coef::OPEN, Default::default()),
            low_at: 0.0,
            squeezer: Squeezer::default(),
            power: 0.0,
            peak: 0.0,
            chain: 1.0,
        }
    }
    /// Vorherigen Stand übernehmen, damit neue Werte nicht knacken
    pub fn inherit(&mut self, old: &Bus) {
        (self.goal, self.now, self.power, self.chain) = (old.goal, old.now, old.power, old.chain);
        self.out = old.out;
    }
    /// Pegel in dB
    pub fn level(&self) -> f32 {
        db(self.power.sqrt())
    }
    pub fn squeezed(&self) -> f32 {
        self.squeezer.by
    }
    /// Wie weit dieser Bus gerade zurückweicht, in dB
    pub fn ducks(&self) -> f32 {
        self.ducked.iter().sum()
    }
    /// `levels`: Pegel aller Busse im letzten Block
    pub fn run(&mut self, n: usize, s: Speakers, levels: &[f32]) {
        let c = s.channels();
        for (k, z) in &mut self.eq {
            self.buf.iter_mut().zip(z).take(c).for_each(|(b, z)| z.run(k, &mut b[..n]));
        }
        if let Some(q) = &self.d.squeeze {
            self.squeezer.run(q, &mut self.buf[..c], n);
        }
        let secs = n as f32 / RATE as f32;
        for (by, d) in self.ducked.iter_mut().zip(&self.d.duck) {
            let want = if levels[d.by] > d.over { d.amount } else { 0.0 };
            let t = if want < *by { d.attack } else { d.release };
            *by += (want - *by) * (1.0 - (-secs / t.max(0.005)).exp());
        }
        let k = 1.0 - (-secs / 0.03).exp();
        self.now.gain += (self.goal.gain - self.now.gain) * k;
        self.now.cutoff *= (self.goal.cutoff / self.now.cutoff).powf(k);
        self.lowpass(n, c);
        let to = self.now.gain * gain(self.ducked.iter().sum()) * self.d.gain;
        let step = (to - self.out) / n as f32;
        let mut most = 0.0f32;
        let mut power = 0.0;
        for b in self.buf.iter_mut().take(c) {
            let mut e = 0.0;
            for (i, x) in b[..n].iter_mut().enumerate() {
                *x *= self.out + step * (i + 1) as f32;
                most = most.max(x.abs());
                e += *x * *x;
            }
            power += e / n as f32;
        }
        self.out = to;
        self.power += (power - self.power) * (1.0 - (-secs / 0.05).exp());
        self.peak = most.max(self.peak * (-secs / 0.6).exp());
    }
    /// Faktor dieses Busses allein
    pub fn own(&self) -> f32 {
        self.out
    }
    fn lowpass(&mut self, n: usize, c: usize) {
        if self.now.cutoff > 19000.0 {
            self.low_at = 0.0;
            return;
        }
        if (self.now.cutoff / self.low_at.max(1.0) - 1.0).abs() > 0.005 {
            self.low.0 = Coef::new(Shape::Lowpass, self.now.cutoff, 0.6, 0.0);
            self.low_at = self.now.cutoff;
        }
        self.buf.iter_mut().zip(&mut self.low.1).take(c).for_each(|(b, z)| z.run(&self.low.0, &mut b[..n]));
    }
    pub fn clear(&mut self) {
        self.buf.iter_mut().for_each(|b| b.fill(0.0));
        self.send.fill(0.0);
    }
}
