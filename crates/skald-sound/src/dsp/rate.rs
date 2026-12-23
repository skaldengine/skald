//! Abtastraten ändern: schnell für Tonhöhe und Doppler, sauber für Dateien und Ausgabegeräte.

/// Weiche Kurve durch vier Punkte, `t` liegt zwischen den beiden mittleren
#[inline]
pub fn hermite(p: [f32; 4], t: f32) -> f32 {
    let c = (p[2] - p[0]) * 0.5;
    let v = p[1] - p[2];
    let w = c + v;
    let a = w + v + (p[3] - p[1]) * 0.5;
    ((a * t - (w + a)) * t + c) * t + p[1]
}

const HALF: usize = 16;
const PHASES: usize = 256;

/// Umrechner von einer festen Rate in eine andere, gefensterter Sinus mit 32 Stützstellen
pub struct Resample {
    table: Vec<[f32; 2 * HALF]>,
    /// Eingabe je Ausgabe
    step: f64,
    pos: f64,
    hist: Vec<[f32; 2]>,
}
impl Resample {
    pub fn new(from: u32, to: u32) -> Self {
        let step = from as f64 / to as f64;
        // Beim Verkleinern der Rate muss weg, was sie nicht mehr darstellen kann
        let cut = (1.0 / step).min(1.0) * 0.96;
        let row = |p: usize| {
            let mut r: [f32; 2 * HALF] = std::array::from_fn(|i| {
                let x = i as f64 - HALF as f64 + 1.0 - p as f64 / PHASES as f64;
                let w = (0.5 + 0.5 * (std::f64::consts::PI * x / HALF as f64).cos()).max(0.0);
                let a = std::f64::consts::PI * x * cut;
                (cut * w * if a.abs() < 1e-9 { 1.0 } else { a.sin() / a }) as f32
            });
            let s: f32 = r.iter().sum();
            r.iter_mut().for_each(|x| *x /= s);
            r
        };
        Self { table: (0..=PHASES).map(row).collect(), step, pos: 0.0, hist: vec![[0.0; 2]; HALF - 1] }
    }
    /// Hängt an `out` an, was sich aus `input` und den Resten von vorher rechnen lässt
    pub fn run(&mut self, input: &[[f32; 2]], out: &mut Vec<[f32; 2]>) {
        self.hist.extend_from_slice(input);
        while self.pos as usize + 2 * HALF <= self.hist.len() {
            out.push(self.one());
            self.pos += self.step;
        }
        let k = (self.pos as usize).min(self.hist.len());
        self.hist.drain(..k);
        self.pos -= k as f64;
    }
    /// Die letzten Werte, wenn nichts mehr kommt
    pub fn finish(&mut self, out: &mut Vec<[f32; 2]>) {
        self.run(&[[0.0; 2]; HALF], out);
    }
    fn one(&self) -> [f32; 2] {
        let (i, f) = (self.pos as usize, self.pos.fract() * PHASES as f64);
        let (a, b, t) = (&self.table[f as usize], &self.table[f as usize + 1], f.fract() as f32);
        let mut s = [0.0; 2];
        for (k, x) in self.hist[i..i + 2 * HALF].iter().enumerate() {
            let w = a[k] + (b[k] - a[k]) * t;
            s[0] += x[0] * w;
            s[1] += x[1] * w;
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_tone_keeps_pitch_and_level() {
        let tone = |r: f32, n: usize| -> Vec<[f32; 2]> {
            (0..n).map(|i| [(i as f32 * 440.0 * std::f32::consts::TAU / r).sin(); 2]).collect()
        };
        let mut out = vec![];
        let mut r = Resample::new(44100, 48000);
        for c in tone(44100.0, 44100).chunks(777) {
            r.run(c, &mut out);
        }
        r.finish(&mut out);
        assert!((out.len() as i32 - 48000).abs() < 20, "{}", out.len());
        let want = tone(48000.0, 48000);
        let worst = (100..47000).map(|i| (out[i][0] - want[i][0]).abs()).fold(0.0, f32::max);
        assert!(worst < 2e-3, "{worst}");
    }
}
