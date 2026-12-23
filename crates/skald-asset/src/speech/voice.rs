//! Eigene Stimme: ein Formant-Synthesizer nach Klatt. Sie klingt künstlich, gehört aber niemandem und taugt für
//! Platzhalter und Geister. Ihre Laute kommen aus derselben Tabelle, mit der das Erkennen arbeitet.
use super::{
    align::Seg,
    phones::{Kind, Phone, get},
    text::{Lang, Word, parse, silence},
};
use std::f32::consts::{PI, TAU};

pub const RATE: f32 = 32_000.0;
/// Fenster der Steuerung in Sekunden
const TICK: f32 = 0.004;

#[derive(Clone, Copy, Debug)]
pub struct Voice {
    /// Tonhöhe in Hz
    pub pitch: f32,
    /// Sprechtempo, 1 = normal
    pub speed: f32,
    /// Höhe der Formanten: unter 1 großer Mensch, über 1 kleiner
    pub size: f32,
    /// Hauch und Rauheit, 0..1
    pub breath: f32,
    pub rough: f32,
    /// Lebhaftigkeit der Satzmelodie
    pub tune: f32,
}
impl Default for Voice {
    fn default() -> Self {
        Self { pitch: 105.0, speed: 1.0, size: 1.0, breath: 0.25, rough: 0.2, tune: 1.0 }
    }
}

/// Laute mit Dauern: betonte länger, vor Pausen gedehnt
pub(super) fn timeline(words: &[Word], v: &Voice) -> Vec<Seg> {
    let mut out = vec![Seg { phone: silence(), from: 0.0, to: 0.12, stress: 0.0 }];
    let mut t = 0.12;
    for w in words {
        let last = w.phones.iter().rposition(|p| get(*p).kind == Kind::Vowel).unwrap_or(0);
        for (k, p) in w.phones.iter().enumerate() {
            let stress = if k != w.stress {
                0.0
            } else if w.heavy {
                1.0
            } else {
                0.5
            };
            let end = if w.pause > 0.0 && k >= last { 1.35 } else { 1.0 };
            let d = get(*p).ms * 0.001 * (1.0 + 0.22 * stress) * end / v.speed;
            out.push(Seg { phone: *p, from: t, to: t + d, stress });
            t += d;
        }
        if w.pause > 0.0 {
            out.push(Seg { phone: silence(), from: t, to: t + w.pause / v.speed, stress: 0.0 });
            t += w.pause / v.speed;
        }
    }
    out.push(Seg { phone: silence(), from: t, to: t + 0.15, stress: 0.0 });
    out
}

/// Melodie: fällt im Satz ab, hebt betonte Silben, geht am Ende hinunter oder bei Fragen hinauf
struct Tune {
    peaks: Vec<(f32, f32)>,
    /// Anfang, Ende und Zeichen jedes Abschnitts
    parts: Vec<(f32, f32, char)>,
}
impl Tune {
    fn new(words: &[Word], segs: &[Seg]) -> Self {
        let peaks = segs.iter().filter(|s| s.stress > 0.0).map(|s| ((s.from + s.to) * 0.5, s.stress)).collect();
        let marks = words.iter().filter(|w| w.pause > 0.0).map(|w| w.mark);
        let mut stops = segs.iter().skip(1).filter(|s| s.phone == silence()).map(|s| s.from);
        let (mut parts, mut a) = (vec![], 0.0);
        for m in marks {
            let b = stops.next().unwrap_or(f32::MAX);
            parts.push((a, b, m));
            a = b;
        }
        parts.push((a, segs.last().unwrap().to, '.'));
        Self { peaks, parts }
    }
    /// Halbtöne über der Grundhöhe
    fn at(&self, t: f32) -> f32 {
        let (a, b, m) = self.parts.iter().find(|p| t < p.1).copied().unwrap_or((0.0, 1.0, '.'));
        let x = ((t - a) / (b - a).max(0.1)).clamp(0.0, 1.0);
        let end = ((t - b) / 0.35 + 1.0).clamp(0.0, 1.0);
        let fall = match m {
            '?' => 5.0,
            ',' => 1.2,
            _ => -3.2,
        };
        let up: f32 = self
            .peaks
            .iter()
            .filter(|p| (p.0 - t).abs() < 0.5)
            .map(|(c, w)| {
                let d = (t - c) / if t < *c { 0.11 } else { 0.17 };
                w * 3.0 * (-d * d).exp()
            })
            .sum();
        2.0 - 4.2 * x + fall * end * end + up * (1.0 - 0.35 * x)
    }
}

/// Zweiter Ordnung: ein Formant, oder umgedreht eine Lücke im Spektrum
#[derive(Default, Clone, Copy)]
struct Res {
    a: f32,
    b: f32,
    c: f32,
    y: [f32; 2],
}
impl Res {
    fn tune(&mut self, f: f32, bw: f32) {
        let r = (-PI * bw / RATE).exp();
        self.c = -r * r;
        self.b = 2.0 * r * (TAU * f / RATE).cos();
        self.a = 1.0 - self.b - self.c;
    }
    fn run(&mut self, x: f32) -> f32 {
        let y = self.a * x + self.b * self.y[0] + self.c * self.y[1];
        self.y = [y, self.y[0]];
        y
    }
}
/// Stellung der Stimme in einem Augenblick
#[derive(Clone, Copy, Default)]
struct Pose {
    f: [f32; 3],
    /// Stimme, Hauch, Rauschen
    amp: [f32; 3],
    noise: [f32; 2],
    nasal: f32,
}
fn pose(p: &Phone, part: f32) -> Pose {
    let mut o = Pose { f: p.f, noise: [p.noise[0], p.noise[1]], ..Default::default() };
    o.amp = match p.kind {
        Kind::Pause => [0.0; 3],
        Kind::Vowel => [1.0, 0.0, 0.0],
        Kind::Glide => [0.62, 0.0, p.noise[2] * 0.5],
        Kind::Nasal => [0.5, 0.0, 0.0],
        Kind::Fric(v) if p.sym == "h" => [if v { 0.4 } else { 0.0 }, 0.45, 0.0],
        Kind::Fric(v) => [if v { 0.42 } else { 0.0 }, 0.0, p.noise[2]],
        // Verschluss, Knall, Hauch
        Kind::Stop(v) if part < 0.62 => [if v { 0.2 } else { 0.0 }, 0.0, 0.0],
        Kind::Stop(v) if part < 0.78 => [if v { 0.35 } else { 0.0 }, 0.0, p.noise[2] * 1.5],
        Kind::Stop(v) => [if v { 0.6 } else { 0.0 }, if v { 0.05 } else { 0.3 }, 0.0],
    };
    o.nasal = (p.kind == Kind::Nasal) as u32 as f32;
    o
}

/// Einen Text sprechen. Liefert Mono mit [`RATE`] Hz und die Laute mit ihren wahren Zeiten.
pub fn speak(text: &str, lang: Lang, v: &Voice) -> (Vec<f32>, Vec<Seg>) {
    let words = parse(text, lang);
    let segs = timeline(&words, v);
    let tune = Tune::new(&words, &segs);
    let len = segs.last().unwrap().to;
    let mut m = Mouth::new(v);
    let (mut out, mut k) = (Vec::with_capacity((len * RATE) as usize), 0);
    let mut now = Pose { f: [500.0, 1500.0, 2500.0], ..Default::default() };
    for i in 0..(len / TICK) as usize {
        let t = i as f32 * TICK;
        while k + 1 < segs.len() && segs[k].to <= t {
            k += 1;
        }
        let s = &segs[k];
        let want = pose(get(s.phone), (t - s.from) / (s.to - s.from));
        // Formanten laufen dem nächsten Laut schon entgegen
        let next = segs.get(k + 1).map_or(want.f, |n| get(n.phone).f);
        let ahead = (1.0 - (s.to - t) / 0.045).clamp(0.0, 1.0) * 0.5;
        let goal: [f32; 3] = std::array::from_fn(|j| want.f[j] + (next[j] - want.f[j]) * ahead);
        let slow = |a: f32, b: f32, tau: f32| a + (b - a) * (1.0 - (-TICK / tau).exp());
        for j in 0..3 {
            now.f[j] = if s.phone == silence() { now.f[j] } else { slow(now.f[j], goal[j], 0.017) };
            let burst = j == 2 && want.amp[2] > now.amp[2];
            now.amp[j] = slow(now.amp[j], want.amp[j], if burst { 0.002 } else { 0.009 });
        }
        now.nasal = slow(now.nasal, want.nasal, 0.012);
        if want.noise[0] > 0.0 {
            now.noise = want.noise;
        }
        let hz = v.pitch * 2f32.powf(tune.at(t) * v.tune / 12.0);
        m.tick(&now, hz, &mut out);
    }
    finish(&mut out);
    (out, segs)
}

/// Kehlkopf und Mundraum
struct Mouth {
    v: Voice,
    form: [Res; 5],
    /// Resonanz und Gegenresonanz der Nase
    nose: Res,
    fric: [Res; 2],
    tilt: f32,
    phase: f32,
    /// Schwankungen der laufenden Schwingung
    wobble: [f32; 2],
    time: f32,
    last: f32,
    seed: u32,
}
impl Mouth {
    fn new(v: &Voice) -> Self {
        Self {
            v: *v,
            form: Default::default(),
            nose: Res::default(),
            fric: Default::default(),
            tilt: 0.0,
            phase: 0.0,
            wobble: [1.0; 2],
            time: 0.0,
            last: 0.0,
            seed: 0x1234_5678,
        }
    }
    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
    fn tick(&mut self, p: &Pose, hz: f32, out: &mut Vec<f32>) {
        let v = self.v;
        let wide = [75.0 + 60.0 * p.nasal, 95.0, 140.0, 230.0, 300.0];
        let f = [p.f[0], p.f[1], p.f[2], 3450.0, 4400.0];
        for (r, (f, b)) in self.form.iter_mut().zip(f.into_iter().zip(wide)) {
            r.tune(f * v.size, b * (1.0 + v.breath * 0.6));
        }
        self.nose.tune(270.0, 90.0);
        let [c, w] = p.noise;
        self.fric[0].tune((c * 0.94).min(RATE * 0.45), (w * 0.55).max(200.0));
        self.fric[1].tune((c * 1.12).min(RATE * 0.45), (w * 0.8).max(300.0));
        for _ in 0..(TICK * RATE) as usize {
            self.time += 1.0 / RATE;
            // Alte Stimmen zittern langsam
            let shake = 1.0 + v.rough * 0.02 * (self.time * 5.1 * TAU).sin();
            self.phase += hz * shake * self.wobble[0] / RATE;
            if self.phase >= 1.0 {
                self.phase -= 1.0;
                self.wobble = [1.0 + self.noise() * v.rough * 0.03, 1.0 + self.noise() * v.rough * 0.35];
            }
            // Luftstrom durch die Stimmlippen, zwei Drittel der Zeit offen, schließt abrupt
            const OPEN: f32 = 0.62;
            let x = self.phase / OPEN;
            let flow = if x < 1.0 { 6.75 * x * x * (1.0 - x) } else { 0.0 };
            let edge = (flow - self.last) * RATE / hz * 0.16;
            self.last = flow;
            self.tilt += (edge - self.tilt) * (0.62 - 0.3 * v.breath);
            let air = self.noise();
            let voice = self.tilt * self.wobble[1] * p.amp[0];
            let puff = air * (p.amp[1] * 0.5 + p.amp[0] * v.breath * 0.1 * (0.3 + flow));
            let mut y = voice + puff;
            if p.nasal > 0.01 {
                y += (self.nose.run(y) - y * 0.65) * p.nasal;
            }
            for r in &mut self.form {
                y = r.run(y);
            }
            let hiss = self.noise() * p.amp[2];
            let hiss = self.fric[0].run(hiss) * 0.7 + self.fric[1].run(hiss) * 0.5;
            out.push(y + hiss * 0.42);
        }
    }
}
/// Gleichstrom weg, sanft begrenzen, auf übliche Lautstärke bringen
fn finish(x: &mut [f32]) {
    let (mut low, mut top) = (0.0, 1e-6f32);
    for v in x.iter_mut() {
        low += (*v - low) * 0.006;
        *v -= low;
        top = top.max(v.abs());
    }
    x.iter_mut().for_each(|v| *v = (*v / top * 1.6).tanh() * 0.72);
}
