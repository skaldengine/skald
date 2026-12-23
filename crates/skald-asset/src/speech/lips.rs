//! Aus Lauten werden Bewegungen: Kiefer und Lippen gleiten ineinander (Cohen und Massaro: jeder Laut herrscht um
//! seine Mitte), Verschlüsse dagegen müssen ganz zugehen. Betonte Silben heben Brauen und Kopf.
use super::{
    align::Seg,
    dsp::{Frame, STEP},
    phones::{Kind, LIPS, get},
};
use crate::packed;
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::{io::Read, path::Path};

/// Kanal der Betonung, hinter den Lippen
pub const STRESS: usize = LIPS;
const CHANNELS: usize = LIPS + 1;
/// Bilder je Sekunde
const RATE: f32 = 60.0;
/// Bei Änderungen an Analyse oder Format erhöhen
pub const LIPS_VERSION: u32 = 1;

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
struct Head {
    version: u32,
    len: f32,
    frames: usize,
    /// Laute mit Anfang und Ende, zum Nachsehen
    phones: Vec<(String, f32, f32)>,
}
/// Lippenbewegung zu einem Klang
#[derive(Default, Clone, Debug)]
pub struct Lips {
    head: Head,
    data: Vec<[u8; CHANNELS]>,
}

impl Lips {
    /// Dauer in Sekunden
    pub fn len(&self) -> f32 {
        self.head.len
    }
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
    pub fn phones(&self) -> &[(String, f32, f32)] {
        &self.head.phones
    }
    /// Werte zur Zeit `t`, davor und danach 0
    pub fn at(&self, t: f32) -> [f32; CHANNELS] {
        let x = t * RATE;
        if self.data.is_empty() || x < 0.0 || x >= self.data.len() as f32 {
            return [0.0; CHANNELS];
        }
        let i = x as usize;
        let (a, b) = (self.data[i], self.data[(i + 1).min(self.data.len() - 1)]);
        std::array::from_fn(|k| (a[k] as f32 + (b[k] as f32 - a[k] as f32) * x.fract()) / 255.0)
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        packed::save(path, 3, &self.head, &[self.data.as_flattened()])
    }
    pub fn load(path: &Path) -> Result<Self> {
        let (mut z, head) = packed::open(path)?;
        let head: Head = serde_json::from_slice(&head)?;
        ensure!(head.version == LIPS_VERSION, "{}: outdated format", path.display());
        let mut data = vec![[0; CHANNELS]; head.frames];
        z.read_exact(data.as_flattened_mut())?;
        Ok(Self { head, data })
    }

    /// `f`: Fenster des Klangs, daraus Lautstärke und Tonhöhe
    pub fn shape(segs: &[Seg], f: &[Frame]) -> Self {
        let len = f.len() as f32 * STEP;
        let n = (len * RATE).ceil() as usize + 1;
        let loud = Loud::new(f);
        let stress = stress(segs, f, &loud);
        let mut lead = 0;
        let data = (0..n)
            .map(|i| {
                let t = i as f32 / RATE;
                while segs.get(lead).is_some_and(|s| s.to < t - 0.35) {
                    lead += 1;
                }
                let near = segs[lead..].iter().take_while(|s| s.from < t + 0.35);
                let mut v = [0.0; CHANNELS];
                v[..LIPS].copy_from_slice(&mouth(near, t, &loud));
                v[STRESS] = stress.iter().map(|(c, w)| w * bump(t - c + 0.03, 0.12, 0.2)).sum::<f32>();
                v.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
            })
            .collect();
        let phones = segs.iter().map(|s| (get(s.phone).sym.to_string(), s.from, s.to)).collect();
        Self { head: Head { version: LIPS_VERSION, len, frames: n, phones }, data }
    }
}

/// Lautstärke zwischen Rauschen (0) und lauten Vokalen (1)
struct Loud(Vec<f32>);
impl Loud {
    fn new(f: &[Frame]) -> Self {
        let mut l: Vec<f32> = f.iter().map(|f| f.level).collect();
        l.sort_by(f32::total_cmp);
        let top = l[(l.len() - 1) * 19 / 20];
        Self(f.iter().map(|f| ((f.level - top) / 30.0 + 1.0).clamp(0.0, 1.1)).collect())
    }
    fn mean(&self, a: f32, b: f32) -> f32 {
        let (a, b) = ((a / STEP) as usize, ((b / STEP) as usize).min(self.0.len()));
        if b <= a { 0.0 } else { self.0[a..b].iter().sum::<f32>() / (b - a) as f32 }
    }
}
/// Glocke mit eigener Breite davor und danach
fn bump(d: f32, before: f32, after: f32) -> f32 {
    let x = d / if d < 0.0 { before } else { after };
    (-x * x * 1.6).exp()
}

/// Kiefer, breit, rund und Zähne mischen sich. Verschlüsse und Zunge folgen den Lauten genau.
fn mouth<'a>(near: impl Iterator<Item = &'a Seg>, t: f32, loud: &Loud) -> [f32; LIPS] {
    const SLOW: [usize; 4] = [0, 1, 2, 5];
    let (mut sum, mut all) = ([0.0; LIPS], [1e-3; LIPS]);
    let mut hard = [0.0f32; LIPS];
    for s in near {
        let p = get(s.phone);
        let (mid, half) = ((s.from + s.to) * 0.5, (s.to - s.from) * 0.5);
        // Abstand vom Laut, innerhalb 0
        let gap = ((t - mid).abs() - half * 0.5).max(0.0);
        let power = match p.kind {
            Kind::Vowel => 1.0 + s.stress * 0.35,
            Kind::Pause => 0.9,
            Kind::Glide => 0.75,
            _ => 0.42,
        };
        let open = match p.kind {
            Kind::Vowel => 0.62 + 0.5 * loud.mean(s.from, s.to) + s.stress * 0.12,
            _ => 1.0,
        };
        for k in SLOW {
            // Rundung beginnt früh und ist zäh, Zähne sind genau
            let (reach, force) = match k {
                0 => (0.055, power * if matches!(p.kind, Kind::Fric(_)) { 1.6 } else { 1.0 }),
                2 => (if t < mid { 0.12 } else { 0.075 }, power * (0.45 + p.lips[2])),
                5 => (0.045, power * (0.6 + p.lips[5])),
                _ => (0.075, power),
            };
            let w = force * (-(gap / reach)).exp();
            sum[k] += w * p.lips[k] * if k == 0 { open } else { 1.0 };
            all[k] += w;
        }
        for k in [3, 4, 6, 7].into_iter().filter(|k| p.lips[*k] > 0.0) {
            // Zu sein muss der Mund schon, wenn der Laut beginnt
            let (pre, post) = if k == 3 { (0.075, 0.06) } else { (0.06, 0.055) };
            let up = ((t - (s.from - pre)) / pre).clamp(0.0, 1.0);
            let down = ((s.to + post * 0.4 - t) / post).clamp(0.0, 1.0);
            let e = |x: f32| x * x * (3.0 - 2.0 * x);
            hard[k] = hard[k].max(p.lips[k] * e(up).min(e(down)));
        }
    }
    let mut v: [f32; LIPS] = std::array::from_fn(|k| if SLOW.contains(&k) { sum[k] / all[k] } else { hard[k] });
    let shut = v[3].max(v[4] * 0.6);
    v[0] *= 1.0 - 0.8 * shut;
    v[5] *= 1.0 - 0.9 * v[3];
    v[1] *= 1.0 - 0.5 * v[3];
    v
}

/// Betonte Silben: Mitte und Stärke. Laut, hoch und lang, und nicht zu dicht hintereinander.
fn stress(segs: &[Seg], f: &[Frame], loud: &Loud) -> Vec<(f32, f32)> {
    let mut hz: Vec<f32> = f.iter().map(|f| f.pitch).filter(|p| *p > 0.0).collect();
    hz.sort_by(f32::total_cmp);
    let mid = hz.get(hz.len() / 2).copied().unwrap_or(120.0);
    let tone = |a: f32, b: f32| {
        let v = &f[(a / STEP) as usize..((b / STEP) as usize).min(f.len())];
        let p: Vec<f32> = v.iter().map(|f| f.pitch).filter(|p| *p > 0.0).collect();
        if p.is_empty() { 0.0 } else { (p.iter().sum::<f32>() / p.len() as f32 / mid).log2() * 12.0 }
    };
    let mut all: Vec<(f32, f32)> = segs
        .iter()
        .filter(|s| get(s.phone).kind == Kind::Vowel)
        .map(|s| {
            let long = ((s.to - s.from) / (get(s.phone).ms * 0.001)).ln().clamp(-1.0, 1.0);
            let w = loud.mean(s.from, s.to) - 0.75 + tone(s.from, s.to) * 0.07 + long * 0.12 + s.stress * 0.32;
            ((s.from + s.to) * 0.5, w)
        })
        .collect();
    all.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut out: Vec<(f32, f32)> = vec![];
    // Höchstens etwa jede zweite Silbe, die stärksten zuerst
    for (t, w) in all.into_iter().filter(|a| a.1 > 0.18) {
        if out.iter().all(|o| (o.0 - t).abs() > 0.55) {
            out.push((t, (w * 1.5).clamp(0.2, 1.0)));
        }
    }
    out
}
