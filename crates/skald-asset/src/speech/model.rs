//! Wie jeder Laut klingen soll: Vorlagen aus der Tabelle und ihr Abstand zum gehörten Klang.
use super::{
    dsp::{BANDS, Frame, STEP, edges, shape},
    phones::{Kind, Phone, get},
};

/// Teil eines Lauts: Verschlusslaute sind erst still, dann knallen sie
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Part {
    All,
    Shut,
    Burst,
}
/// Vorlage: Form des Spektrums, Lautstärke, stimmhaft
#[derive(Clone)]
pub(super) struct Model {
    pub band: [f32; BANDS],
    pub level: f32,
    pub voiced: f32,
    pub ms: f32,
}
#[derive(Clone, Copy)]
pub(super) struct State {
    pub phone: u8,
    pub part: Part,
    /// Darf fehlen: Pausen zwischen Wörtern
    pub skip: bool,
    pub stress: f32,
}

/// Verstärkung einer Reihe von Formanten in dB
fn formants(p: &Phone, f: f32) -> f32 {
    let all = [(p.f[0], 80.0), (p.f[1], 110.0), (p.f[2], 160.0), (3500.0, 250.0), (4500.0, 300.0)];
    let gain = |(c, b): (f32, f32)| {
        let (c2, f2) = (c * c, f * f);
        c2 / ((c2 - f2).powi(2) + (b * f).powi(2)).sqrt().max(1.0)
    };
    20.0 * all.into_iter().map(gain).product::<f32>().max(1e-6).log10() - 6.0 * (f / 120.0).max(1.0).log2()
}
/// `warp`: Länge des Rachens, über 1 = höhere Formanten
pub(super) fn model(p: &Phone, part: Part, warp: f32) -> Model {
    let e = edges();
    let voice = |f: f32| {
        let nasal = if p.kind == Kind::Nasal { -14.0 * ((f - 350.0) / 400.0).clamp(0.0, 1.0) } else { 0.0 };
        formants(p, f / warp) + nasal
    };
    let noise = |f: f32| {
        let [c, w, s] = p.noise;
        let d = (f / warp.sqrt() - c) / (w * 0.6);
        20.0 * (s.max(0.01)).log10() - 4.3 * d * d.abs().min(3.0) - 8.0
    };
    let bar = |f: f32| -4.0 - 26.0 * (f / 200.0).max(1.0).log2();
    let add = |a: f32, b: f32| 10.0 * (10f32.powf(a / 10.0) + 10f32.powf(b / 10.0)).log10();
    let at = |f: f32| match (p.kind, part) {
        (Kind::Pause, _) | (Kind::Stop(false), Part::Shut) => 0.0,
        (Kind::Stop(true), Part::Shut) => bar(f),
        (Kind::Fric(true), _) => add(noise(f), bar(f)),
        (Kind::Fric(false) | Kind::Stop(_), _) => noise(f),
        _ => voice(f),
    };
    let mut band = std::array::from_fn(|b| at(e[b + 1]).max(-45.0));
    shape(&mut band);
    let (level, voiced, ms) = match (p.kind, part) {
        (Kind::Stop(v), Part::Shut) => (if v { -20.0 } else { -36.0 }, if v { 0.7 } else { 0.15 }, p.ms * 0.68),
        (Kind::Stop(_), _) => (p.level, 0.3, p.ms * 0.36),
        (Kind::Pause, _) => (p.level, 0.1, p.ms),
        (Kind::Fric(v), _) => (p.level, if v { 0.75 } else { 0.15 }, p.ms),
        _ => (p.level, 0.95, p.ms),
    };
    Model { band, level, voiced, ms }
}
pub(super) fn parts(p: u8) -> &'static [Part] {
    if matches!(get(p).kind, Kind::Stop(_)) { &[Part::Shut, Part::Burst] } else { &[Part::All] }
}

/// Der Klang mit seinen Bezugsgrößen: lauteste Vokale und Grundrauschen
pub(super) struct Sound<'a> {
    pub f: &'a [Frame],
    pub top: f32,
    pub floor: f32,
    /// Klangfarbe von Stimme und Mikrofon, wird beim ersten Durchgang gelernt
    pub bias: [f32; BANDS],
}
impl<'a> Sound<'a> {
    pub fn new(f: &'a [Frame]) -> Self {
        let mut l: Vec<f32> = f.iter().map(|f| f.level).collect();
        l.sort_by(f32::total_cmp);
        let at = |q: f32| l[((l.len() - 1) as f32 * q) as usize];
        let top = at(0.95);
        Self { f, top, floor: at(0.03).max(top - 60.0), bias: [0.0; BANDS] }
    }
    pub fn cost(&self, m: &Model, quiet: bool, i: usize) -> f32 {
        let f = &self.f[i];
        let level = f.level - self.top;
        if quiet {
            // Stille: nur die Lautstärke zählt. Das Rauschen darunter klingt überall anders
            let line = (self.floor - self.top + 9.0).max(m.level);
            return ((level - line).max(0.0) / 5.0).powi(2).min(30.0) + f.voiced * 1.5;
        }
        let d: f32 = (0..BANDS).map(|b| ((f.band[b] - self.bias[b] - m.band[b]) / 9.0).powi(2).min(6.0)).sum();
        d / BANDS as f32 * 5.0
            + ((level - m.level) / 11.0).powi(2).min(8.0)
            + ((f.voiced - m.voiced) / 0.4).powi(2) * 0.8
    }
}
/// Ein Zustand mit aufsummierten Kosten
pub(super) struct Row {
    pub sum: Vec<f32>,
    /// Übliche, kürzeste und längste Dauer in Fenstern
    pub len: f32,
    pub min: usize,
    pub max: usize,
}
impl Row {
    pub fn new(s: &Sound, m: &Model, st: State, tempo: f32) -> Self {
        let quiet = get(st.phone).kind == Kind::Pause || st.part == Part::Shut && m.voiced < 0.5;
        let mut sum = vec![0.0; s.f.len() + 1];
        for i in 0..s.f.len() {
            sum[i + 1] = sum[i] + s.cost(m, quiet, i);
        }
        let len = m.ms * 0.001 / STEP * tempo * if st.stress > 0.5 { 1.2 } else { 1.0 };
        let pause = get(st.phone).kind == Kind::Pause;
        let (min, max) = if pause { (3, 400) } else { ((len * 0.3) as usize, (len * 4.0) as usize + 4) };
        Self { sum, len, min: min.max(1), max }
    }
    pub fn cost(&self, from: usize, to: usize, pause: bool) -> f32 {
        let d = (to - from) as f32;
        let odd = if pause { 0.0 } else { ((d / self.len).ln() / 0.5).powi(2) * 1.8 };
        self.sum[to] - self.sum[from] + odd
    }
}
