//! Klang ansehen und ausmessen: Bilder, Lautheit, Nachhallzeit. So „hört“ auch, wer keine Ohren hat.
mod decay;
mod picture;
mod text;

pub use decay::{decay, decay_in};
pub use picture::picture;

use crate::{RATE, clip::Pcm, db, dsp::Loudness};
use serde::Serialize;

/// Kennzahlen einer Aufnahme
#[derive(Clone, Debug, Serialize)]
pub struct Facts {
    pub seconds: f32,
    pub channels: usize,
    /// LUFS über alles, Pausen zählen nicht
    pub loudness: f32,
    /// Lauteste 0,4 s
    pub loudest: f32,
    /// dB, 0 = Vollausschlag
    pub peak: f32,
    pub rms: f32,
    /// Anteil der Zeit unter -60 dB
    pub silence: f32,
    /// Abtastungen am Anschlag
    pub clipped: usize,
    /// Schwerpunkt der Höhen in Hz: dumpf unter 500, hell über 3000
    pub centre: f32,
    /// Nachhallzeit nach dem lautesten Augenblick, falls es danach ausklingt
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decay: Option<f32>,
}
/// Alle Kanäle zu einem
pub fn mono(x: &[f32], channels: usize) -> Vec<f32> {
    x.chunks_exact(channels).map(|f| f.iter().sum::<f32>() / channels as f32).collect()
}
pub fn facts(x: &[f32], channels: usize) -> Facts {
    let n = x.len() / channels;
    // Der Basskanal zählt nicht mit
    let used: Vec<Vec<f32>> = (0..channels)
        .filter(|c| channels < 6 || *c != 3)
        .map(|c| x.iter().skip(c).step_by(channels).copied().collect())
        .collect();
    let mut l = Loudness::new(used.len());
    let mut loudest = -120.0f32;
    let step = RATE as usize / 10;
    for a in (0..n).step_by(step) {
        let part: Vec<&[f32]> = used.iter().map(|c| &c[a..(a + step).min(n)]).collect();
        l.run(&part);
        loudest = loudest.max(l.momentary());
    }
    let m = mono(x, channels);
    let parts: Vec<f32> =
        m.chunks(480).map(|p| (p.iter().map(|x| x * x).sum::<f32>() / p.len() as f32).sqrt()).collect();
    Facts {
        seconds: n as f32 / RATE as f32,
        channels,
        loudness: l.integrated(),
        loudest,
        peak: db(x.iter().fold(0.0, |a: f32, x| a.max(x.abs()))),
        rms: db((x.iter().map(|x| x * x).sum::<f32>() / x.len().max(1) as f32).sqrt()),
        silence: parts.iter().filter(|p| **p < 0.001).count() as f32 / parts.len().max(1) as f32,
        clipped: x.iter().filter(|x| x.abs() >= 0.9999).count(),
        centre: centre(&m),
        decay: decay(&m),
    }
}
fn centre(m: &[f32]) -> f32 {
    let f = crate::dsp::Fft::new(2048);
    let (mut a, mut b) = (0.0f64, 0.0f64);
    let hop = (m.len() / 400).max(1024);
    for i in (0..m.len().saturating_sub(2047)).step_by(hop) {
        for (k, l) in f.levels(&m[i..i + 2048]).iter().enumerate().skip(1) {
            let e = (l * l) as f64;
            a += e * k as f64 * RATE as f64 / 2048.0;
            b += e;
        }
    }
    if b > 0.0 { (a / b) as f32 } else { 0.0 }
}
/// Ganze Datei als Kette von Abtastungen
pub fn facts_of(p: &Pcm) -> Facts {
    let x: Vec<f32> = p.data.iter().map(|v| *v as f32 / 32768.0).collect();
    facts(&x, p.channels)
}
