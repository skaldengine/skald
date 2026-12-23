//! Der Raum um den Hörer. Ändert er sich stark, übernimmt ein frischer Hall, und der alte klingt in Ruhe aus:
//! Wer aus der Höhle tritt, hört sie hinter sich noch einen Moment.
use super::{SpaceSet, speakers::Speakers};
use crate::{
    BLOCK, RATE,
    dsp::{Binaural, Delay, Fdn},
};
use glam::Vec3;

/// So viele Klänge haben zugleich einzelne Echos
const LINES: usize = 12;
/// Ab diesem Verhältnis der Größen ist es ein anderer Raum
const OTHER: f32 = 1.55;

pub struct Space {
    halls: [Fdn; 3],
    /// Wer gerade gespeist wird, und wie stark jeder
    active: usize,
    feed: [f32; 3],
    since: f32,
    pub bed: Box<[[f32; BLOCK]; 8]>,
    pub corners: [Vec3; 8],
    pub lines: Vec<Box<Delay>>,
    heads: Vec<Binaural>,
    begun: bool,
}
impl Space {
    pub fn new() -> Self {
        let s = |i: usize, b: usize| if i >> b & 1 == 0 { -1.0 } else { 1.0 };
        Self {
            halls: [Fdn::new(11), Fdn::new(12), Fdn::new(13)],
            active: 0,
            feed: [1.0, 0.0, 0.0],
            since: 1.0,
            bed: Box::new([[0.0; BLOCK]; 8]),
            corners: std::array::from_fn(|i| Vec3::new(s(i, 0), s(i, 1) * 0.7, s(i, 2)).normalize()),
            lines: (0..LINES).map(|_| Box::new(Delay::new(super::voice::LONGEST))).collect(),
            heads: (0..8).map(|_| Binaural::default()).collect(),
            begun: false,
        }
    }
    pub fn set(&mut self, s: &SpaceSet) {
        // Was keine Zahl ist, liefe in den Leitungen für immer im Kreis
        let h = &s.hall;
        if !(h.path + h.level + h.rt.iter().chain(&h.sides).sum::<f32>()).is_finite() {
            return;
        }
        if s.cut || !self.begun {
            (self.begun, self.active) = (true, 0);
            self.feed = [1.0, 0.0, 0.0];
            self.halls[0].begin(s.hall);
            // Auch was in den anderen noch nachklingt, gehört zu dem Ort davor
            self.halls[1..].iter_mut().filter(|h| h.rings()).for_each(|h| h.begin(h.hall()));
            return;
        }
        let k = s.hall.path / self.halls[self.active].hall().path;
        if (1.0 / OTHER..OTHER).contains(&k) || self.since < 0.35 {
            return self.halls[self.active].set(s.hall);
        }
        // Der leiseste der beiden anderen wird der neue
        let (a, b) = ((self.active + 1) % 3, (self.active + 2) % 3);
        let next = if !self.halls[a].rings() || self.feed[a] <= self.feed[b] { a } else { b };
        self.halls[next].begin(s.hall);
        self.feed[next] = 0.0;
        (self.active, self.since) = (next, 0.0);
    }
    pub fn ringing(&self) -> usize {
        self.halls.iter().filter(|h| h.rings()).count()
    }
    /// `x` in den Hall, dann alles aus acht Richtungen auf die Lautsprecher
    pub fn run(&mut self, x: &[f32], s: Speakers, out: &mut [[f32; BLOCK]]) {
        let n = x.len();
        self.since += n as f32 / RATE as f32;
        for (i, h) in self.halls.iter_mut().enumerate() {
            let goal = if i == self.active { 1.0 } else { 0.0 };
            let (from, k) = (self.feed[i], 1.0 - (-(n as f32) / (RATE as f32 * 0.12)).exp());
            self.feed[i] += (goal - from) * k;
            let step = (self.feed[i] - from) / n as f32;
            let mut y = [0.0; BLOCK];
            if from > 1e-4 || self.feed[i] > 1e-4 {
                y.iter_mut().zip(x).enumerate().for_each(|(i, (y, x))| *y = x * (from + step * (i + 1) as f32));
            }
            h.run(&y[..n], &mut self.bed);
        }
        let quiet = self.bed.iter().all(|b| b[..n].iter().all(|x| x.abs() < 1e-7));
        for ((b, dir), head) in self.bed.iter_mut().zip(self.corners).zip(&mut self.heads) {
            if !quiet && s == Speakers::Headphones {
                let (l, r) = out.split_at_mut(1);
                head.run(&b[..n], dir, [&mut l[0][..n], &mut r[0][..n]]);
            } else if !quiet {
                for (g, o) in s.pan(dir, 0.25).into_iter().zip(out.iter_mut()).filter(|g| g.0 > 0.0) {
                    o.iter_mut().zip(&b[..n]).for_each(|(o, x)| *o += x * g);
                }
            }
            b[..n].fill(0.0);
        }
    }
}
