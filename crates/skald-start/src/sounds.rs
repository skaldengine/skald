//! Klänge der Startspiele aus Schwingungen und Rauschen. Mono, 48 kHz, 16 Bit.
use anyhow::{Context, Result};
use rayon::prelude::*;
use skald_asset::make::rnd;
use std::{collections::BTreeMap, f32::consts::TAU, path::Path};

mod band;
mod guns;
mod pitch;

const RATE: f32 = 48_000.0;
type Make = fn() -> Vec<f32>;
const ALL: [(&str, Make); 32] = [
    ("coin", coin),
    ("jump", jump),
    ("land", land),
    ("spring", spring),
    ("click", click),
    ("door", door),
    ("hurt", hurt),
    ("shot", shot),
    ("hit", hit),
    ("boom", boom),
    ("win", || tune(&[523.3, 659.3, 784.0, 1046.5], 0.11, 0.7)),
    ("lose", || tune(&[392.0, 349.2, 293.7, 220.0], 0.17, 0.8)),
    ("point", || tune(&[659.3, 987.8], 0.09, 0.5)),
    ("slide", slide),
    ("build", build),
    ("wind", wind),
    ("hum", hum),
    ("chime", band::chime),
    ("bass", band::bass),
    ("kick", band::kick),
    ("snare", band::snare),
    ("hat", band::hat),
    ("repeater", guns::repeater),
    ("scatter", guns::scatter),
    ("longshot", guns::longshot),
    ("reload", guns::reload),
    ("ball", pitch::ball),
    ("post", pitch::post),
    ("whistle", pitch::whistle),
    ("crowd", pitch::crowd),
    ("cheer", pitch::cheer),
    ("honk", honk),
];
pub fn find(name: &str) -> Option<Make> {
    ALL.iter().find(|a| a.0 == name).map(|a| a.1)
}
pub fn write(dir: &Path, names: &[impl AsRef<str> + Sync]) -> Result<()> {
    if names.is_empty() {
        return Ok(());
    }
    std::fs::create_dir_all(dir)?;
    names.par_iter().map(AsRef::as_ref).try_for_each(|n| {
        let f = find(n).with_context(|| format!("there is no sound '{n}'"))?;
        std::fs::write(dir.join(format!("{n}.wav")), wav(&f()))?;
        crate::progress::step();
        Ok(())
    })
}
/// Klänge vom Lager der Engine, dieselben wie mit `skald sound new NAME --like ART`
pub fn stock(dir: &Path, all: &BTreeMap<String, String>) -> Result<()> {
    if all.is_empty() {
        return Ok(());
    }
    std::fs::create_dir_all(dir)?;
    all.par_iter().try_for_each(|(name, like)| {
        let kind = skald_tones::find(like).with_context(|| format!("there is no sound '{like}' in stock"))?;
        for (i, file) in skald_tones::files(name, kind.versions).iter().enumerate() {
            let clip = kind.make(&skald_tones::Want::default(), i)?;
            std::fs::write(dir.join(format!("{file}.wav")), clip.wav())?;
        }
        crate::progress::step();
        Ok(())
    })
}
fn wav(a: &[f32]) -> Vec<u8> {
    let (n, rate) = (a.len() as u32 * 2, RATE as u32);
    let mut o = b"RIFF".to_vec();
    o.extend((36 + n).to_le_bytes());
    o.extend(b"WAVEfmt ");
    o.extend(16u32.to_le_bytes());
    [1u16, 1].iter().for_each(|v| o.extend(v.to_le_bytes()));
    [rate, rate * 2].iter().for_each(|v| o.extend(v.to_le_bytes()));
    [2u16, 16].iter().for_each(|v| o.extend(v.to_le_bytes()));
    o.extend(b"data");
    o.extend(n.to_le_bytes());
    a.iter().for_each(|v| o.extend(((v.clamp(-1.0, 1.0) * 32_000.0) as i16).to_le_bytes()));
    o
}
/// `secs` lang, `f` bekommt Sekunden und Nummer
fn make(secs: f32, mut f: impl FnMut(f32, i32) -> f32) -> Vec<f32> {
    let n = (secs * RATE) as i32;
    // Die letzten 5 ms laufen aus, damit nichts knackt
    (0..n).map(|i| f(i as f32 / RATE, i) * ((n - i) as f32 / 240.0).min(1.0)).collect()
}
fn noise(i: i32, s: u32) -> f32 {
    rnd(i, 0, s) * 2.0 - 1.0
}
/// Tiefpass, der seine Grenze mitbekommt
struct Low(f32);
impl Low {
    fn run(&mut self, x: f32, hz: f32) -> f32 {
        self.0 += (x - self.0) * (1.0 - (-TAU * hz / RATE).exp());
        self.0
    }
}
/// Ton mit gleitender Höhe: sammelt die Phase
struct Tone(f32);
impl Tone {
    fn run(&mut self, hz: f32) -> f32 {
        self.0 = (self.0 + hz / RATE).fract();
        (self.0 * TAU).sin()
    }
}
fn bell(t: f32, hz: f32, fade: f32) -> f32 {
    let p = t * hz * TAU;
    ((p).sin() + 0.45 * (p * 2.76).sin() * (-t * 9.0).exp() + 0.2 * (p * 5.4).sin() * (-t * 22.0).exp())
        * (-t * fade).exp()
        * (t * 900.0).min(1.0)
}
fn coin() -> Vec<f32> {
    make(0.5, |t, _| 0.26 * bell(t, 1318.5, 14.0) + if t > 0.055 { 0.32 * bell(t - 0.055, 1975.5, 8.0) } else { 0.0 })
}
fn tune(notes: &[f32], step: f32, tail: f32) -> Vec<f32> {
    make(notes.len() as f32 * step + tail, |t, _| {
        let sum: f32 = notes
            .iter()
            .enumerate()
            .filter(|(k, _)| t >= *k as f32 * step)
            .map(|(k, hz)| {
                let t = t - k as f32 * step;
                bell(t, *hz, 5.0) + 0.4 * bell(t, *hz * 0.5, 4.0)
            })
            .sum();
        0.2 * sum
    })
}
fn jump() -> Vec<f32> {
    let (mut a, mut l) = (Tone(0.0), Low(0.0));
    make(0.22, |t, i| {
        let air = l.run(noise(i, 1), 900.0 + 5000.0 * t) * (t * 60.0).min(1.0) * (-t * 16.0).exp();
        0.55 * air + 0.12 * a.run(170.0 + 900.0 * t) * (-t * 14.0).exp()
    })
}
fn land() -> Vec<f32> {
    let (mut a, mut l) = (Tone(0.0), Low(0.0));
    make(0.24, |t, i| {
        0.75 * a.run(115.0 * (-t * 9.0).exp() + 42.0) * (-t * 20.0).exp()
            + 0.6 * l.run(noise(i, 2), 1500.0) * (-t * 38.0).exp()
    })
}
fn spring() -> Vec<f32> {
    let mut a = Tone(0.0);
    make(0.6, |t, _| {
        let hz = 150.0 + 420.0 * (1.0 - (-t * 7.0).exp()) + 38.0 * (t * 62.0).sin() * (-t * 5.0).exp();
        let x = a.run(hz);
        0.42 * (x + 0.35 * x * x * x) * (-t * 5.5).exp() * (t * 400.0).min(1.0)
    })
}
fn click() -> Vec<f32> {
    let mut l = Low(0.0);
    make(0.16, |t, i| {
        let k = |a: f32| if t > a { (-(t - a) * 170.0).exp() } else { 0.0 };
        let body = (t * 1450.0 * TAU).sin() * 0.3 + (t * 420.0 * TAU).sin() * 0.45;
        0.75 * (k(0.0) + 0.7 * k(0.055)) * (body + 0.7 * l.run(noise(i, 3), 5200.0))
    })
}
fn door() -> Vec<f32> {
    let (mut a, mut l, mut b) = (Tone(0.0), Low(0.0), Low(0.0));
    make(1.25, |t, i| {
        let on = (t * 18.0).min(1.0) * ((1.1 - t) * 14.0).clamp(0.0, 1.0);
        let motor = a.run(62.0 + 20.0 * (t * 2.5).min(1.0)).signum() * 0.3;
        let grind = l.run(noise(i, 4), 700.0) * (0.75 + 0.25 * (t * 26.0 * TAU).sin());
        let stop = if t > 1.05 { (-(t - 1.05) * 26.0).exp() * (t * 74.0 * TAU).sin() } else { 0.0 };
        0.7 * on * b.run(motor + grind, 1300.0) + 0.7 * stop
    })
}
fn hurt() -> Vec<f32> {
    let (mut a, mut l) = (Tone(0.0), Low(0.0));
    make(0.32, |t, i| {
        let x = a.run(260.0 * (-t * 5.0).exp() + 70.0);
        (0.5 * x.signum() * 0.5 + 0.5 * x) * 0.6 * (-t * 12.0).exp()
            + 0.5 * l.run(noise(i, 5), 2400.0) * (-t * 30.0).exp()
    })
}
fn shot() -> Vec<f32> {
    let (mut a, mut l) = (Tone(0.0), Low(0.0));
    make(0.42, |t, i| {
        let crack = l.run(noise(i, 6), 9000.0 * (-t * 13.0).exp() + 260.0) * (-t * 13.0).exp();
        (1.5 * crack + 0.8 * a.run(170.0 * (-t * 26.0).exp() + 46.0) * (-t * 17.0).exp()).tanh() * 0.85
    })
}
fn hit() -> Vec<f32> {
    let mut l = Low(0.0);
    make(0.14, |t, i| {
        0.8 * l.run(noise(i, 7), 3200.0) * (-t * 44.0).exp() + 0.4 * (t * 190.0 * TAU).sin() * (-t * 34.0).exp()
    })
}
fn boom() -> Vec<f32> {
    let (mut a, mut l) = (Tone(0.0), Low(0.0));
    make(1.6, |t, i| {
        let roar = l.run(noise(i, 8), 2600.0 * (-t * 3.2).exp() + 90.0) * (-t * 2.9).exp();
        (2.6 * roar + 1.1 * a.run(88.0 * (-t * 5.0).exp() + 30.0) * (-t * 4.0).exp()).tanh() * 0.9
    })
}
fn slide() -> Vec<f32> {
    let (mut l, mut h) = (Low(0.0), Low(0.0));
    make(0.8, |t, i| {
        let x = l.run(noise(i, 9), 2600.0 - 1700.0 * t);
        0.8 * (x - h.run(x, 320.0)) * (t * 24.0).min(1.0) * (1.0 - t / 0.8)
    })
}
fn build() -> Vec<f32> {
    let mut l = Low(0.0);
    make(0.6, |t, i| {
        let knock = |a: f32, hz: f32| {
            if t < a { 0.0 } else { ((t - a) * hz * TAU).sin() * (-(t - a) * 26.0).exp() }
        };
        let dust = l.run(noise(i, 10), 1400.0) * (-t * 8.0).exp() * 0.35;
        0.6 * (knock(0.0, 210.0) + knock(0.13, 245.0) + knock(0.25, 180.0)) + dust
    })
}
/// Eine Gans: zwei Silben, die zweite tiefer und länger
fn honk() -> Vec<f32> {
    let (mut a, mut l) = (Tone(0.0), Low(0.0));
    make(0.42, |t, i| {
        let (s, hz, long) = if t < 0.15 { (t, 430.0, 0.14) } else { (t - 0.15, 350.0, 0.27) };
        let on = (s * 90.0).min(1.0) * ((long - s) * 40.0).clamp(0.0, 1.0);
        let x = a.run(hz * (1.0 - 0.5 * s));
        0.5 * on * l.run((x * 4.0).tanh() + 0.5 * x * x + 0.15 * noise(i, 13), 2600.0)
    })
}
/// Schleife ohne hörbare Naht: Anfang und Ende laufen ineinander
fn lap(secs: f32, f: impl FnMut(f32, i32) -> f32) -> Vec<f32> {
    let a = make(secs + 1.0, f);
    let (n, x) = ((secs * RATE) as usize, RATE as usize);
    (0..n)
        .map(|i| {
            let k = (i as f32 / x as f32).min(1.0) * TAU / 4.0;
            if i < x { a[i] * k.sin() + a[n + i] * k.cos() } else { a[i] }
        })
        .collect()
}
fn wind() -> Vec<f32> {
    let (mut l, mut b) = (Low(0.0), Low(0.0));
    lap(9.0, |t, i| {
        let gust = 0.5 + 0.28 * (t * TAU / 9.0 * 2.0).sin() + 0.2 * (t * TAU / 9.0 * 5.0 + 1.0).sin();
        let x = l.run(noise(i, 11), 260.0 + 620.0 * gust);
        1.5 * (x - b.run(x, 90.0)) * (0.35 + 0.65 * gust)
    })
}
fn hum() -> Vec<f32> {
    let mut l = Low(0.0);
    lap(6.0, |t, i| {
        let s = |hz: f32| (t * hz * TAU).sin();
        0.16 * s(50.0) + 0.10 * s(100.0) + 0.05 * s(150.5) + 0.03 * s(301.0) + 0.5 * l.run(noise(i, 12), 160.0)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stock_sounds_arrive_in_all_versions() {
        let dir = std::env::temp_dir().join(format!("skald-stock-{}", std::process::id()));
        stock(&dir, &BTreeMap::from([("hieb".into(), "swing".into())])).unwrap();
        let names: Vec<_> = (1..5).map(|i| dir.join(format!("hieb_{i}.wav"))).collect();
        assert!(names.iter().all(|p| p.metadata().is_ok_and(|m| m.len() > 5000)), "{names:?}");
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(stock(&dir, &BTreeMap::from([("x".into(), "nothing".into())])).is_err());
        std::fs::remove_dir_all(&dir).ok();
    }
    /// Laut genug zum Hören, nie übersteuert
    #[test]
    fn sounds_have_a_sane_level() {
        for (n, f) in ALL {
            let a = f();
            let top = a.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            assert!(a.iter().all(|v| v.is_finite()) && (0.08..=1.0).contains(&top), "{n}: {top}");
        }
    }
}
