//! Verbrennungsmotoren und Elektromotoren. Jede Zündung ist ein Druckstoß im Krümmer ihrer Zylinderbank, dahinter ein
//! Rohr, das ihn zurückwirft, und ein Topf, der die Höhen schluckt. Was einen V8 blubbern und einen Zwölfzylinder
//! singen lässt, folgt aus der Zündfolge, nicht aus Aufnahmen.
//! Werte: [Last 0..1, Drehzahl in 1000/min, Rauheit, Auspuff]
use super::{Moving, PART, Synth, Values};
use crate::dsp::{Delay, Noise, Shape};

pub struct Kind {
    /// Zündungen in zwei Umdrehungen: Stelle 0..1 und Bank
    fire: &'static [(f32, u8)],
    /// Länge der Rohre in Metern, je Bank
    pipe: [f32; 2],
    /// Klang: Höhen im Auspuff, Mechanik, Nageln, Turbolader
    bright: f32,
    gears: f32,
    knock: f32,
    turbo: f32,
    /// Lautstärke, damit alle gleich laut sind
    level: f32,
}
const fn kind(fire: &'static [(f32, u8)], pipe: [f32; 2], bright: f32, gears: f32, level: f32) -> Kind {
    Kind { fire, pipe, bright, gears, knock: 0.0, turbo: 0.0, level }
}
macro_rules! even {
    ($n:literal: $($b:literal)*) => {{
        const N: usize = [$($b as u8),*].len();
        const F: [(f32, u8); N] = {
            let b = [$($b as u8),*];
            let mut out = [(0.0, 0); N];
            let mut i = 0;
            while i < N { out[i] = (i as f32 / $n as f32, b[i]); i += 1; }
            out
        };
        &F
    }};
}
pub const I3: Kind = kind(even!(3: 0 0 0), [1.9, 1.9], 0.8, 0.5, 1.0);
pub const I4: Kind = Kind { turbo: 0.35, ..kind(even!(4: 0 0 0 0), [2.3, 2.3], 0.75, 0.5, 0.9) };
pub const I5: Kind = Kind { turbo: 0.5, ..kind(even!(5: 0 0 0 0 0), [2.4, 2.4], 1.0, 0.5, 0.85) };
pub const I6: Kind = kind(even!(6: 0 0 0 1 1 1), [2.2, 2.35], 0.9, 0.6, 0.8);
/// Boxer: ungleich lange Krümmer, daher das Poltern
pub const F4: Kind = Kind { turbo: 0.35, ..kind(even!(4: 0 1 1 0), [1.5, 3.1], 0.6, 0.5, 0.95) };
pub const F6: Kind = kind(even!(6: 0 1 0 1 0 1), [1.7, 1.85], 1.25, 1.0, 0.75);
pub const V6: Kind = kind(even!(6: 0 1 0 1 0 1), [2.1, 2.5], 0.85, 0.6, 0.8);
/// Kreuzebene: Auf jeder Seite kommen zwei Zündungen kurz hintereinander
pub const V8: Kind = kind(even!(8: 0 1 1 0 1 0 0 1), [2.6, 2.9], 0.7, 0.4, 0.8);
pub const V8FLAT: Kind = kind(even!(8: 0 1 0 1 0 1 0 1), [1.6, 1.68], 1.3, 0.9, 0.7);
pub const V10: Kind = kind(even!(10: 0 1 0 1 0 1 0 1 0 1), [1.5, 1.6], 1.4, 1.0, 0.68);
pub const V12: Kind = kind(even!(12: 0 1 0 1 0 1 0 1 0 1 0 1), [1.35, 1.42], 1.35, 0.9, 0.65);
pub const DIESEL: Kind = Kind { knock: 1.0, turbo: 1.0, ..kind(even!(6: 0 0 0 0 0 0), [3.6, 3.6], 0.32, 0.7, 1.05) };
/// Zweitakter mit einem Zylinder: zündet bei jeder Umdrehung
pub const KART: Kind = kind(even!(2: 0 0), [0.85, 0.85], 1.8, 0.8, 0.85);

const RATE: f32 = 48000.0;

pub struct Engine {
    k: &'static Kind,
    v: Values,
    r: Noise,
    /// Stand in zwei Umdrehungen
    turn: f32,
    next: usize,
    rpm: f32,
    load: f32,
    /// Druckstoß je Bank: schnell und langsam fallend
    burst: [[f32; 2]; 2],
    pipe: [Delay; 2],
    back: [f32; 2],
    pot: [Moving; 2],
    hiss: Moving,
    body: Moving,
    metal: Moving,
    whine: f32,
    spool: f32,
    dc: [f32; 2],
    /// Nachbrenner beim Gaswegnehmen
    pop: f32,
}
impl Engine {
    pub fn new(seed: u32, v: Values, k: &'static Kind) -> Self {
        let mut hiss = Moving::new(Shape::Bandpass, 0.7);
        hiss.tune(1800.0);
        Self {
            k,
            v,
            r: Noise::new(seed),
            turn: 0.0,
            next: 0,
            rpm: v[1] * 1000.0,
            load: v[0],
            burst: [[0.0; 2]; 2],
            pipe: [0, 1].map(|b| Delay::new((k.pipe[b] / 343.0 * 2.0 * RATE) as usize + 8)),
            back: [0.0; 2],
            pot: [0, 1].map(|_| Moving::new(Shape::Lowpass, 0.6)),
            hiss,
            body: Moving::new(Shape::Peak, 0.9),
            metal: Moving::new(Shape::Bandpass, 1.4),
            whine: 0.0,
            spool: 0.0,
            dc: [0.0; 2],
            pop: 0.0,
        }
    }
}
impl Synth for Engine {
    fn set(&mut self, v: Values) {
        self.v = v;
    }
    fn fill(&mut self, out: &mut [[f32; 2]]) -> bool {
        let [load, rpm, rough, loud] = self.v;
        let k = self.k;
        for part in out.chunks_mut(PART) {
            let ease = part.len() as f32 / RATE;
            // Bilder kommen 60-mal je Sekunde, die Drehzahl steigt trotzdem ohne Stufen
            self.rpm += (rpm.max(0.2) * 1000.0 - self.rpm) * (ease / 0.022).min(1.0);
            self.load += (load - self.load) * (ease / 0.03).min(1.0);
            let fast = (self.rpm / 7000.0).min(1.6);
            let push = 0.22 + 0.78 * self.load;
            for b in 0..2 {
                self.pot[b].tune((240.0 + 1500.0 * fast + 3600.0 * self.load * loud) * (0.45 + 0.75 * k.bright));
            }
            self.metal.tune(1500.0 + 2600.0 * fast);
            self.body.c = crate::dsp::Coef::new(Shape::Peak, 95.0 + 70.0 * fast, 0.9, 5.0);
            self.spool += (self.load * fast.min(1.0) - self.spool) * (ease / 0.35).min(1.0);
            let step = self.rpm / 120.0 / RATE;
            // Ein Stoß dauert einen Teil der Umdrehung, nicht eine feste Zeit
            let (rise, fall) = ((-1.0 / (RATE * 0.00035)).exp(), (-step * 11.0 - 1.0 / (RATE * 0.004)).exp());
            let whine_step = self.rpm / 60.0 * 23.0 / RATE;
            for o in part {
                self.turn += step;
                if self.turn >= 1.0 {
                    self.turn -= 1.0;
                    self.next = 0;
                }
                while self.next < k.fire.len() && self.turn >= k.fire[self.next].0 {
                    let bank = k.fire[self.next].1 as usize;
                    self.next += 1;
                    let uneven = 1.0 + (self.r.unit() - 0.5) * (0.14 + 0.75 * rough * (1.0 - 0.6 * fast.min(1.0)));
                    let a = push * uneven;
                    self.burst[bank] = [self.burst[bank][0] + a, self.burst[bank][1] + a];
                    // Unverbranntes knallt im Auspuff, wenn das Gas zugeht
                    if self.load < 0.06 && self.rpm > 2600.0 && self.r.unit() < 0.05 * loud * rough {
                        self.pop = 0.5 + self.r.unit();
                    }
                }
                let white = self.r.white();
                let mut y = 0.0;
                for b in 0..2 {
                    let e = &mut self.burst[b];
                    (e[0], e[1]) = (e[0] * fall, e[1] * rise);
                    let gas = e[0] - e[1];
                    let x = gas * (1.0 + white * (0.12 + 0.5 * self.load * k.bright.min(1.0)));
                    // Offenes Ende: Der Stoß kommt umgekehrt und dumpfer zurück
                    let d = (k.pipe[b] / 343.0 * 2.0 * RATE) as usize;
                    let r = self.pipe[b].get(d);
                    self.back[b] += (r - self.back[b]) * 0.42;
                    let s = x - self.back[b] * (0.52 + 0.14 * self.load);
                    self.pipe[b].push(s);
                    y += self.pot[b].tick(s);
                }
                if self.pop > 0.001 {
                    self.pop *= 0.9988;
                    y += white * self.pop * self.pop * 1.4;
                }
                // Gleichanteil weg
                self.dc[1] = y - self.dc[0] + 0.996 * self.dc[1];
                self.dc[0] = y;
                let y = self.body.tick(self.dc[1]);
                let drive = 0.9 + 1.7 * loud * push;
                let exhaust = (y * drive).tanh() / drive.sqrt();
                // Ansaugen rauscht, Ventile und Ketten rasseln, Zahnräder heulen
                let gas = self.burst[0][0] + self.burst[1][0];
                let intake = self.hiss.tick(white) * gas * 0.26 * push;
                let rattle = self.metal.tick(white) * (0.02 + 0.05 * fast) * k.gears * (0.4 + gas);
                self.whine = (self.whine + whine_step) % 1.0;
                let w = self.whine * std::f32::consts::TAU;
                let gears = (w.sin() + 0.4 * (w * 2.0).sin()) * 0.010 * k.gears * fast;
                let knock = self.metal.tick(self.burst[0][1] * white) * k.knock * 1.6;
                let t = (w * (4.6 + 2.5 * self.spool)).sin() * k.turbo * self.spool * self.spool * 0.02;
                let v = (exhaust * (0.55 + 0.45 * loud) + intake + rattle + gears + knock + t) * k.level * 0.5;
                *o = [v; 2];
            }
        }
        true
    }
}

/// Elektromotor: drei Ordnungen der Drehzahl, dazu das Zirpen des Wechselrichters
pub struct Electric {
    v: Values,
    r: Noise,
    rpm: f32,
    load: f32,
    turn: [f32; 4],
    air: Moving,
}
impl Electric {
    pub fn new(seed: u32, v: Values) -> Self {
        let air = Moving::new(Shape::Bandpass, 0.8);
        Self { v, r: Noise::new(seed), rpm: v[1] * 1000.0, load: v[0], turn: [0.0; 4], air }
    }
}
impl Synth for Electric {
    fn set(&mut self, v: Values) {
        self.v = v;
    }
    fn fill(&mut self, out: &mut [[f32; 2]]) -> bool {
        let [load, rpm, _, loud] = self.v;
        for part in out.chunks_mut(PART) {
            let ease = part.len() as f32 / RATE;
            self.rpm += (rpm * 1000.0 - self.rpm) * (ease / 0.03).min(1.0);
            self.load += (load - self.load) * (ease / 0.04).min(1.0);
            let fast = (self.rpm / 14000.0).min(1.5);
            self.air.tune(500.0 + 2600.0 * fast);
            let hz = self.rpm / 60.0;
            let steps = [hz * 4.0, hz * 9.0, hz * 24.0, 4800.0 + 900.0 * fast].map(|f| f.min(15000.0) / RATE);
            for o in part {
                let mut y = 0.0;
                for (i, a) in [0.30, 0.20, 0.10 * (0.4 + self.load), 0.015 * self.load].into_iter().enumerate() {
                    self.turn[i] = (self.turn[i] + steps[i]) % 1.0;
                    y += (self.turn[i] * std::f32::consts::TAU).sin() * a;
                }
                let v =
                    y * (0.25 + 0.75 * self.load) * fast.min(1.0).sqrt() + self.air.tick(self.r.white()) * fast * 0.12;
                *o = [v * (0.35 + 0.4 * loud); 2];
            }
        }
        true
    }
}
