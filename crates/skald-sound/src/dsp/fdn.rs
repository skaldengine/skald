//! Nachhall: 16 Leitungen, die sich gegenseitig speisen (feedback delay network). Jede dämpft drei Bänder so, dass
//! der Hall genau nach der verlangten Zeit um 60 dB gefallen ist. Heraus kommen acht Richtungen.
use super::{
    Noise,
    bands::{HIGH, LOW},
    rate::hermite,
};
use crate::{BLOCK, RATE, SPEED};

pub const LINES: usize = 16;
/// Längste Leitung in Abtastungen, Zweierpotenz
const MAX: usize = 8192;
/// Längen relativ zur mittleren, ohne gemeinsame Teiler verteilt
const SPAN: [f32; LINES] =
    [0.531, 0.593, 0.641, 0.702, 0.757, 0.823, 0.877, 0.941, 1.003, 1.071, 1.139, 1.217, 1.289, 1.373, 1.459, 1.553];

/// Wie ein Raum nachhallt
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hall {
    /// Nachhallzeit in Sekunden: unter 400 Hz, dazwischen, über 3500 Hz
    pub rt: [f32; 3],
    /// Mittlerer Weg zwischen zwei Wänden in Metern
    pub path: f32,
    /// Hall einer Quelle im Verhältnis zu ihrem direkten Schall in 1 m Abstand
    pub level: f32,
    /// Anteil aus jeder der acht Richtungen (Ecken eines Würfels), im Mittel 1
    pub sides: [f32; 8],
}
struct Diffuse {
    buf: Vec<f32>,
    at: usize,
}
impl Diffuse {
    fn tick(&mut self, x: f32) -> f32 {
        let d = self.buf[self.at];
        let v = x - d * 0.62;
        self.buf[self.at] = v;
        self.at = (self.at + 1) % self.buf.len();
        d + v * 0.62
    }
}
pub struct Fdn {
    buf: Vec<[f32; LINES]>,
    at: usize,
    len: [f32; LINES],
    /// Dämpfung je Band und Leitung
    damp: [[f32; LINES]; 3],
    z: [[f32; LINES]; 2],
    soft: [Diffuse; 4],
    out: [f32; 8],
    goal: [f32; 8],
    phase: f32,
    hall: Hall,
    /// So lange war es schon still (Abtastungen)
    quiet: usize,
}
impl Fdn {
    pub fn new(seed: u32) -> Self {
        let mut r = Noise::new(seed);
        let soft = [142.0, 107.0, 379.0, 277.0]
            .map(|n: f32| Diffuse { buf: vec![0.0; (n * r.range(0.93, 1.07)) as usize * 48 / 30], at: 0 });
        let hall = Hall { rt: [0.3; 3], path: 5.0, level: 0.0, sides: [1.0; 8] };
        let mut f = Self {
            buf: vec![[0.0; LINES]; MAX],
            at: 0,
            len: [600.0; LINES],
            damp: [[0.0; LINES]; 3],
            z: [[0.0; LINES]; 2],
            soft,
            out: [0.0; 8],
            goal: [0.0; 8],
            phase: r.unit(),
            hall,
            quiet: usize::MAX / 2,
        };
        f.begin(hall);
        f
    }
    /// Raum von vorn, was noch klang, ist weg
    pub fn begin(&mut self, h: Hall) {
        self.buf.iter_mut().for_each(|x| *x = [0.0; LINES]);
        self.soft.iter_mut().for_each(|d| d.buf.fill(0.0));
        self.z = [[0.0; LINES]; 2];
        // Sehr kleine Räume klängen sonst wie eine Röhre, sehr große wie einzelne Schläge
        let mean = (h.path / SPEED).clamp(0.017, 0.085) * RATE as f32;
        self.len = SPAN.map(|k| (mean * k).round().min(MAX as f32 - 40.0));
        self.hall = Hall { level: -1.0, ..h };
        self.set(h);
        self.out = self.goal;
        self.quiet = usize::MAX / 2;
    }
    pub fn hall(&self) -> Hall {
        self.hall
    }
    /// Zeiten und Lautstärke ändern, die Größe bleibt
    pub fn set(&mut self, h: Hall) {
        if h == self.hall {
            return;
        }
        let one = |rt: f32, len: f32| 10f32.powf(-3.0 * len / (RATE as f32 * rt.max(0.05)));
        for (d, rt) in self.damp.iter_mut().zip(h.rt) {
            for (d, l) in d.iter_mut().zip(self.len) {
                *d = one(rt, l);
            }
        }
        // Die Energie des ganzen Nachhalls eines Schlags soll `level²` sein
        let g = one(h.rt[1], self.len.iter().sum::<f32>() / LINES as f32).powi(2).min(0.9999);
        let k = h.level * ((1.0 - g) / g.max(1e-4)).sqrt();
        self.goal = h.sides.map(|s| s * k);
        self.hall = Hall { path: self.hall.path, ..h };
    }
    /// Klingt hier noch etwas?
    pub fn rings(&self) -> bool {
        self.quiet < MAX
    }
    /// Addiert den Hall von `x` auf acht Richtungen
    pub fn run(&mut self, x: &[f32], bed: &mut [[f32; BLOCK]; 8]) {
        let loud = x.iter().any(|x| x.abs() > 1e-6);
        if !loud && !self.rings() {
            self.out = self.goal;
            return;
        }
        let (a, b) = (pole(LOW), pole(HIGH));
        let step: [f32; 8] = std::array::from_fn(|i| (self.goal[i] - self.out[i]) / x.len() as f32);
        let mut most = 0.0f32;
        for (n, x) in x.iter().enumerate() {
            let x = self.soft.iter_mut().fold(*x, |x, d| d.tick(x));
            let mut y = self.read();
            for k in 0..LINES {
                self.z[0][k] += a * (y[k] - self.z[0][k]);
                self.z[1][k] += b * (y[k] - self.z[1][k]);
                let (lo, hi) = (self.z[0][k], self.z[1][k]);
                y[k] = lo * self.damp[0][k] + (hi - lo) * self.damp[1][k] + (y[k] - hi) * self.damp[2][k];
            }
            for i in 0..8 {
                self.out[i] += step[i];
                let s = y[i] - y[i + 8];
                most = most.max(s.abs());
                bed[i][n] += s * self.out[i];
            }
            mix(&mut y);
            // Vorzeichen im Wechsel: Der erste Schlag kommt aus allen Richtungen verschieden an
            for (k, y) in y.iter_mut().enumerate() {
                *y += x * if (k * 7) & 4 == 0 { 0.25 } else { -0.25 };
            }
            self.at = (self.at + 1) & (MAX - 1);
            self.buf[self.at] = y;
        }
        self.quiet = if loud || most > 1e-5 { 0 } else { self.quiet + x.len() };
    }
    /// Enden der Leitungen. Die Hälfte schwankt leicht in der Länge, das nimmt dem Hall den metallischen Klang
    #[inline]
    fn read(&mut self) -> [f32; LINES] {
        self.phase = (self.phase + 0.83 / RATE as f32).fract();
        let w = wave(self.phase);
        std::array::from_fn(|k| {
            let i = self.at.wrapping_sub(self.len[k] as usize - 1);
            if k & 1 == 0 {
                return self.buf[i & (MAX - 1)][k];
            }
            let d = 9.0 + 7.0 * if k & 2 == 0 { w } else { -w } * (1.0 - k as f32 * 0.03);
            let (j, t) = (d as usize, d.fract());
            let i = i.wrapping_add(8);
            // Vier Punkte: Eine Gerade durch zwei nähme bei jedem Umlauf Höhen weg
            let p = |o: usize| self.buf[i.wrapping_add(1).wrapping_sub(j + o) & (MAX - 1)][k];
            hermite([p(0), p(1), p(2), p(3)], t)
        })
    }
}
fn pole(hz: f32) -> f32 {
    1.0 - (-std::f32::consts::TAU * hz / RATE as f32).exp()
}
/// Fast ein Sinus
fn wave(p: f32) -> f32 {
    let t = if p < 0.5 { p * 4.0 - 1.0 } else { 3.0 - p * 4.0 };
    t * (1.5 - 0.5 * t * t)
}
/// Hadamard-Matrix: Jede Leitung speist jede, die Energie bleibt gleich
#[inline]
fn mix(y: &mut [f32; LINES]) {
    for s in [1, 2, 4, 8] {
        for i in (0..LINES).filter(|i| i & s == 0) {
            (y[i], y[i + s]) = (y[i] + y[i + s], y[i] - y[i + s]);
        }
    }
    y.iter_mut().for_each(|y| *y *= 0.25);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::decay_in;
    fn ring(h: Hall) -> Vec<f32> {
        let mut f = Fdn::new(1);
        f.begin(h);
        let mut out = vec![];
        for b in 0..(RATE as usize * 4 / BLOCK) {
            let mut x = [0.0; BLOCK];
            x[0] = if b == 0 { 1.0 } else { 0.0 };
            let mut bed = [[0.0; BLOCK]; 8];
            f.run(&x, &mut bed);
            out.extend((0..BLOCK).map(|n| bed.iter().map(|s| s[n]).sum::<f32>()));
        }
        out
    }
    #[test]
    fn hall_lasts_as_long_as_asked() {
        for (rt, path) in [(0.5, 3.0), (1.6, 12.0), (3.0, 25.0)] {
            let h = Hall { rt: [rt; 3], path, level: 1.0, sides: [1.0; 8] };
            let got = decay_in(&ring(h), 80.0, 9000.0).unwrap();
            assert!((got / rt - 1.0).abs() < 0.12, "wanted {rt}, got {got}");
        }
    }
    #[test]
    fn energy_matches_the_level() {
        let e: f32 = ring(Hall { rt: [1.5; 3], path: 10.0, level: 0.5, sides: [1.0; 8] }).iter().map(|x| x * x).sum();
        // Acht Richtungen ohne Zusammenhang, ihre Summe hat die Summe der Energien
        assert!((e.sqrt() / 0.5 - 1.0).abs() < 0.35, "{}", e.sqrt());
    }
}
