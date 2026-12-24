//! Woraus Klänge entstehen: Rauschen, Töne, Körner, Blasen, klingende Körper und die gerechneten Klänge der Engine.
use crate::{
    EARLY, FADE,
    buf::{Buf, HZ, hit, saw, sine},
};
use skald_sound::{
    dsp::{Noise, Slow},
    synth::{self, Synth},
};
use std::f32::consts::TAU;

pub struct Kit {
    pub r: Noise,
    /// Länge einer Schleife in Sekunden. Sonst die übliche Länge, gedehnt wird im Hintergrund
    pub secs: f32,
    /// 0 = weich und dumpf, 1 = hart und hell
    pub hard: f32,
    time: f32,
    pitch: f32,
}
impl Kit {
    pub fn new(seed: u32, secs: f32, hard: f32, time: f32, pitch: f32) -> Self {
        let mut r = Noise::new(seed);
        // Nahe Keime fangen ähnlich an
        for _ in 0..8 {
            r.unit();
        }
        Self { r, secs, hard, time, pitch }
    }
    fn len(&self, secs: f32) -> usize {
        (secs * self.time * HZ).round().max(1.0) as usize
    }
    fn buf(&self, x: Vec<f32>) -> Buf {
        Buf::new(x, self.time, self.pitch)
    }
    pub fn rnd(&mut self, a: f32, b: f32) -> f32 {
        self.r.range(a, b)
    }
    /// Zufällig um höchstens diesen Anteil daneben
    pub fn near(&mut self, x: f32, part: f32) -> f32 {
        x * self.r.range(1.0 - part, 1.0 + part)
    }
    pub fn seed(&mut self) -> u32 {
        (self.r.unit() * 1e6) as u32 + 1
    }
    pub fn still(&self, secs: f32) -> Buf {
        self.buf(vec![0.0; self.len(secs)])
    }
    pub fn noise(&mut self, secs: f32) -> Buf {
        let x = (0..self.len(secs)).map(|_| self.r.white()).collect();
        self.buf(x)
    }
    /// Welle mit wandernder Höhe, `shape` macht aus der Phase 0..1 den Wert
    pub fn wave(&self, secs: f32, hz: impl Fn(f32) -> f32, shape: impl Fn(f32) -> f32) -> Buf {
        // Doppelt genau: Nach zwanzig Sekunden muss die Phase noch aufgehen
        let (mut p, k) = (0.0f64, 1.0 / (HZ * self.time));
        let one = |i: usize| {
            p = (p + (hz(i as f32 * k) * self.pitch) as f64 / HZ as f64).fract();
            shape(p as f32)
        };
        self.buf((0..self.len(secs)).map(one).collect())
    }
    pub fn tone(&self, secs: f32, hz: impl Fn(f32) -> f32) -> Buf {
        self.wave(secs, hz, sine)
    }
    /// Sägezahn um `mid` Hz: Streicher, Stimmen, Maschinen
    pub fn rough(&self, secs: f32, mid: f32, hz: impl Fn(f32) -> f32) -> Buf {
        let step = (mid * self.pitch / HZ).clamp(1e-4, 0.4);
        self.wave(secs, hz, move |p| saw(p, step))
    }
    /// So viel muss ein endloser Klang liefern: Vorlauf, Schleife, Blende
    pub fn all(&self) -> f32 {
        self.secs + EARLY + FADE + 0.1
    }
    /// Etwas geschieht in einer Schleife nach `at` Sekunden. Kurz nach der Naht steht es zweimal da, damit die Blende
    /// auf beiden Seiten dasselbe findet
    pub fn event(&self, o: &mut Buf, at: f32, gain: f32, b: Buf) {
        if at < FADE {
            o.lay(EARLY + at + self.secs, gain, b.clone());
        }
        o.lay(EARLY + at, gain, b);
    }
    /// Höhe, die in einer Schleife genau aufgeht
    pub fn even(&self, hz: f32) -> f32 {
        (hz * self.pitch * self.secs).round().max(1.0) / self.secs / self.pitch
    }
    /// Dumpfer Stoß, dessen Ton fällt
    pub fn thump(&mut self, hz: f32, secs: f32) -> Buf {
        let hz = self.near(hz, 0.08);
        self.tone(secs * 6.0, move |t| hz * (1.0 + 1.3 * (-t / 0.012).exp())).env(move |t| hit(t, 0.0015, secs))
    }
    /// Kurzes Rauschen in einem Band
    pub fn slap(&mut self, hz: f32, q: f32, secs: f32) -> Buf {
        let hz = self.near(hz, 0.12);
        self.noise(secs * 6.0 + 0.004).band(hz, q).env(move |t| hit(t, 0.0004, secs))
    }
    /// `n` Körner in `secs`. `when` macht aus dem Zufall 0..1 die Stelle 0..1
    pub fn grains(&mut self, n: usize, secs: f32, hz: [f32; 2], ms: [f32; 2], when: impl Fn(f32) -> f32) -> Buf {
        let mut o = self.still(secs);
        for _ in 0..n {
            let (at, f) = (when(self.r.unit()) * secs, self.pick(hz));
            let (d, g) = (self.r.range(ms[0], ms[1]) * 0.001, 0.08 + self.r.unit().powi(2));
            let b = self.noise(d * 5.0).band(f, 1.3).env(move |t| hit(t, 0.0002, d));
            o.lay(at, g, b);
        }
        o
    }
    /// Zwischen zwei Höhen, so verteilt, wie das Ohr sie hört
    pub fn pick(&mut self, hz: [f32; 2]) -> f32 {
        hz[0] * (hz[1] / hz[0]).powf(self.r.unit())
    }
    /// `n` Blasen im Wasser: kurze Töne, die beim Verklingen steigen
    pub fn bubbles(&mut self, n: usize, secs: f32, hz: [f32; 2], when: impl Fn(f32) -> f32) -> Buf {
        let mut o = self.still(secs);
        for _ in 0..n {
            let (at, f) = (when(self.r.unit()) * secs, self.pick(hz));
            // Radius aus der Tonhöhe (Minnaert), daraus die Dämpfung
            let r = 3.0 / f;
            let damp = 0.13 / r + 0.0072 * r.powf(-1.5);
            let (d, up) = (1.0 / damp, damp * self.r.range(0.0, 0.10));
            let g = 0.1 + self.r.unit().powi(2);
            o.lay(at, g, self.tone(d * 6.0, move |t| f * (1.0 + up * t)).env(move |t| hit(t, 0.0008, d)));
        }
        o
    }
    /// Ein Körper klingt nach: `ex` regt seine Eigentöne an. `secs`: Zeitkonstante des tiefsten, `loss`: wie viel
    /// schneller hohe vergehen
    pub fn ring(&mut self, ex: Buf, base: f32, secs: f32, loss: f32, ratios: &[f32]) -> Buf {
        let mut x = ex.x;
        x.resize(x.len().max(self.len(secs * 6.0)), 0.0);
        let mut o = vec![0.0; x.len()];
        for (i, k) in ratios.iter().enumerate() {
            let hz = base * k * self.pitch * self.r.range(0.99, 1.01);
            if hz > HZ * 0.45 {
                continue;
            }
            let d = secs * self.time / k.powf(loss) * self.r.range(0.85, 1.15);
            let (r, w) = ((-1.0 / (d.max(0.0005) * HZ)).exp(), TAU * hz / HZ);
            let (a, b) = (2.0 * r * w.cos(), -r * r);
            let g = w.sin() * self.r.range(0.45, 1.0) / (1.0 + i as f32 * 0.22);
            let mut y = [0.0f32; 2];
            for (o, x) in o.iter_mut().zip(&x) {
                let s = x * g + a * y[0] + b * y[1];
                y = [s, y[0]];
                *o += s;
            }
        }
        self.buf(o)
    }
    /// Schlag der Engine auf `wood`, `stone`, `metal` oder `glass`: Wucht, Tonhöhe, Nachklingen, Härte
    pub fn strike(&mut self, what: &str, power: f32, tone: f32, ring: f32, hard: f32) -> Buf {
        let v = [power, tone * self.pitch, ring, hard];
        let mut s = synth::make(what, self.seed(), v).expect("a blow the engine knows");
        let mut x = vec![];
        loop {
            let mut part = [[0.0; 2]; 256];
            let go = s.fill(&mut part);
            x.extend(part.iter().map(|p| p[0]));
            // Metall klingt sechs Sekunden, so lange wartet niemand
            if !go || x.len() > HZ as usize * 3 {
                break;
            }
        }
        let n = x.len();
        x.iter_mut().rev().take(480.min(n)).enumerate().for_each(|(i, x)| *x *= i as f32 / 480.0);
        self.buf(x)
    }
    /// Endloser Klang der Engine
    pub fn flow(&mut self, what: &str, v: [f32; 4], secs: f32) -> Buf {
        let v = [v[0], v[1] * self.pitch, v[2], v[3]];
        let mut s = synth::make(what, self.seed(), v).expect("a sound the engine knows");
        let mut x = vec![[0.0; 2]; self.len(secs)];
        s.fill(&mut x);
        self.buf(x.iter().map(|x| x[0]).collect())
    }
    /// Wert 0..1, der weich wandert, im Mittel `hz` neue Ziele je Sekunde
    pub fn drift(&mut self, secs: f32, hz: f32) -> Buf {
        let mut s = Slow::new(hz / self.time, &mut self.r);
        let x = (0..self.len(secs)).map(|_| s.next(1, &mut self.r)).collect();
        self.buf(x)
    }
}
/// Zwei Verläufe malgenommen, etwa Rauschen mit [`Kit::drift`]
pub fn times(mut a: Buf, b: &Buf) -> Buf {
    a.x.iter_mut().zip(&b.x).for_each(|(a, b)| *a *= b);
    a
}
