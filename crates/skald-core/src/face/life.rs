//! Was ein Gesicht von selbst tut: blinzeln, atmen und nie ganz stillhalten.
use super::{Sum, desc::LifeDesc, gaze};
use crate::scene::Rng;

#[derive(Clone)]
pub(super) struct Life {
    t: f32,
    /// Bis zum nächsten Lidschlag
    wait: f32,
    /// Laufender Lidschlag: Zeit, Tiefe, Tempo
    blink: Option<(f32, f32, f32)>,
    phase: [f32; 8],
}

pub(super) struct Now {
    /// Geschlossen, 0..1
    pub lid: f32,
    /// Links, rechts, Mitte, −1..1
    pub brow: [f32; 3],
    pub mouth: [f32; 2],
    pub breath: f32,
    pub head: [f32; 3],
}

/// Verlauf eines Lidschlags: schnell zu, kurz halten, langsamer auf. Sekunden
const SHUT: f32 = 0.085;
const HELD: f32 = 0.03;
const OPEN: f32 = 0.21;

fn lid(t: f32) -> f32 {
    let s = |x: f32| x * x * (3.0 - 2.0 * x);
    if t < SHUT {
        s(t / SHUT)
    } else if t < SHUT + HELD {
        1.0
    } else {
        // Das letzte Stück öffnet am langsamsten
        (1.0 - ((t - SHUT - HELD) / OPEN).min(1.0)).powf(1.7)
    }
}

impl Life {
    pub fn new(d: &LifeDesc, rng: &mut Rng) -> Self {
        let phase = std::array::from_fn(|_| rng.range(0.0, 6.3));
        Self { t: 0.0, wait: rng.range(0.3, d.blink.max(0.4)), blink: None, phase }
    }
    pub fn step(&mut self, dt: f32, d: &LifeDesc, sum: &Sum, g: &gaze::Now, talk: f32, rng: &mut Rng) -> Now {
        self.t += dt;
        let lid = self.blink(dt, d, sum, g, talk, rng);
        let m = d.micro * (1.0 + 0.8 * talk);
        let n = |k: usize, f: f32| {
            let (a, b) = (self.phase[k], self.phase[(k + 3) % 8]);
            ((self.t * f + a).sin() + (self.t * f * 1.618 + b).sin() * 0.7 + (self.t * f * 2.71 + a * b).sin() * 0.3)
                * 0.5
                * m
        };
        // Gleicher Takt wie die Brust in `anim/layers.rs`
        let breath = (self.t * 1.55).sin() * d.breath;
        Now {
            lid,
            brow: [n(0, 0.9), n(1, 0.83), n(2, 0.6)],
            mouth: [n(3, 0.7), n(4, 0.62)],
            breath,
            head: [n(5, 0.55) * 0.9, n(6, 0.47) * 0.8 + breath * 0.35, n(7, 0.36) * 0.7],
        }
    }
    fn blink(&mut self, dt: f32, d: &LifeDesc, sum: &Sum, g: &gaze::Now, talk: f32, rng: &mut Rng) -> f32 {
        if d.blink <= 0.0 {
            return 0.0;
        }
        self.wait -= dt;
        // Große Blicksprünge nehmen den Lidschlag mit
        let leap = g.leap > 14.0 && rng.f() < 0.55;
        if self.blink.is_none() && (self.wait <= 0.0 || leap) {
            let depth = if rng.f() < 0.12 { rng.range(0.55, 0.8) } else { 1.0 };
            self.blink = Some((0.0, depth, rng.range(0.85, 1.2)));
            // Schiefe Verteilung: meist bald, selten lange nicht. Beim Reden öfter, manchmal doppelt
            let mean = d.blink * (1.0 + sum.blink).max(0.15) / (1.0 + 0.5 * talk);
            let pause = 0.35 - 0.72 * (1.0 - rng.f() * 0.985).ln();
            // Kein `clamp`: Wer sehr oft blinzelt, hat eine obere Grenze unter der unteren
            self.wait = if rng.f() < 0.1 { 0.36 } else { (mean * pause).min(mean * 3.5).max(0.5) };
        }
        let Some((t, depth, speed)) = &mut self.blink else { return 0.0 };
        *t += dt / *speed;
        let v = lid(*t) * *depth;
        if *t > SHUT + HELD + OPEN {
            self.blink = None;
        }
        v
    }
}
