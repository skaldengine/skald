//! Musik: ein Stück mit zwei Teilen, ruhig und Kampf, dazu zwei kurze Motive für Sieg und Niederlage. Jede Spur ist
//! eine Datei. Welche davon klingen, entscheidet im Spiel die Stärke (`music:intensity`).
mod drums;
mod parts;
mod styles;
mod theory;
mod voices;

pub use styles::{ALL, Layer, Style, find};

use crate::{
    Clip, Want,
    buf::HZ,
    level::{self, LOUD, PEAK, Sides},
    mix, room,
};
use anyhow::{Result, ensure};
use rayon::prelude::*;
use skald_sound::{dsp::Noise, gain};

/// Eine Datei des Stücks
pub struct Track {
    /// Ende des Dateinamens: `calm_pad`
    pub name: String,
    pub clip: Clip,
    /// Lautstärke in der Mischung (dB)
    pub volume: f32,
    pub rise: Option<[f32; 2]>,
}
pub struct Part {
    pub name: &'static str,
    pub bars: u32,
    pub tracks: Vec<Track>,
}
pub struct Piece {
    pub bpm: f32,
    pub beats: u32,
    /// Lautstärke des Ganzen (dB): Alle Spuren zusammen erreichen die gemeinsame Lautheit und übersteuern nicht
    pub volume: f32,
    pub parts: Vec<Part>,
    /// Kurze Motive, im Takt gespielt
    pub stings: Vec<Track>,
}
impl Style {
    fn bar(&self) -> f32 {
        self.beats as f32 * 60.0 / self.bpm
    }
    /// Länge des ruhigen Teils ohne eigene Angabe
    pub fn secs(&self) -> f32 {
        8.0 * self.bar()
    }
    pub fn make(&'static self, w: &Want) -> Result<Piece> {
        w.check()?;
        ensure!(w.size == 1.0, "Music has no --size. Its key and tempo come from --like, the seed changes the key");
        let bars = match w.secs {
            None => 8,
            Some(s) => {
                let most = 32.0 * self.bar();
                ensure!(
                    (2.0..=most).contains(&s),
                    "--secs of '{}' must lie between 2 and {most:.0}, not {s}",
                    self.name
                );
                ((s / self.bar() / 4.0).round() as u32).clamp(1, 8) * 4
            }
        };
        let mut r = Noise::new(mix(w.seed, 1000, 0));
        for _ in 0..8 {
            r.unit();
        }
        let root = self.root + theory::pick(&mut r, 7) as i32 - 3;
        let parts = [("calm", bars, self.calm, self.quiet), ("fight", 8, self.fight, self.loud)];
        let mut all = vec![];
        for (p, (name, bars, chords, layers)) in parts.into_iter().enumerate() {
            let row = chords[theory::pick(&mut r, chords.len())];
            let chords: Vec<i32> = (0..bars as usize).map(|i| row[i % 4]).collect();
            let song = parts::Song { style: self, root, chords, hard: w.hard };
            let tracks = layers
                .par_iter()
                .enumerate()
                .map(|(i, l)| {
                    let seed = mix(w.seed, 2000 + p as u32, i as u32);
                    let clip = finish(song.play(l, seed), w, seed);
                    Track { name: format!("{name}_{}", l.name), clip, volume: l.volume, rise: l.rise }
                })
                .collect();
            all.push(Part { name, bars, tracks });
        }
        let stings = [("win", true), ("lose", false)].map(|(name, good)| {
            let seed = mix(w.seed, 3000, good as u32);
            let clip = finish(parts::sting(self, root, good, w.hard, seed), w, seed);
            Track { name: name.into(), clip, volume: 0.0, rise: None }
        });
        let volume = all.iter().map(|p| fit(p, self.bar())).fold(6.0, f32::min);
        Ok(Piece { bpm: self.bpm, beats: self.beats, volume, parts: all, stings: stings.into() })
    }
}
/// Raum und Pegel, wie bei allen Klängen
fn finish(mut sides: Sides, w: &Want, seed: u32) -> Clip {
    // Heller oder dunkler, nie dröhnend
    for s in &mut sides {
        let b = crate::buf::Buf::new(std::mem::take(s), 1.0, 1.0);
        *s = b.high(30.0).bright((w.hard - 0.5) * 8.0).x;
    }
    room::add(&mut sides, w.room.max(0.35), false, seed);
    level::level(&mut sides, false);
    Clip { sides, looped: false }
}
/// Um wie viel dB der Teil leiser muss, damit alle Spuren zusammen passen. Was über das Ende klingt, liegt beim
/// Wiederholen über dem Anfang
fn fit(p: &Part, bar: f32) -> f32 {
    let n = (p.bars as f32 * bar * HZ) as usize;
    let mut sum: Sides = vec![vec![0.0; n]; 2];
    for t in &p.tracks {
        let g = gain(t.volume);
        for (o, x) in sum.iter_mut().zip(&t.clip.sides) {
            x.iter().enumerate().for_each(|(i, x)| o[i % n] += x * g);
        }
    }
    (LOUD - level::loudness(&sum, true)).min(PEAK - level::peak_db(&sum))
}
