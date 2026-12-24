//! Klänge und Musik aus Regeln, ohne Aufnahmen: Schritte, Hiebe, Treffer, Schüsse, Türen, Wetter, Tiere, Musik mit
//! Ebenen für Ruhe und Kampf. Gleiche Saat, gleiche Datei. Weiß nichts von Spiel und Welt.
//!
//! Eine Art ist eine Funktion in `kinds/`, die [`kit::Kit`] benutzt, und eine Zeile in [`stock`]. Um Lautheit, Spitzen,
//! Nahtstellen und Hall kümmert sich keine von ihnen, das macht [`Kind::make`] für alle gleich.
mod buf;
mod kinds;
mod kit;
pub mod level;
mod room;
pub mod song;
mod stock;
#[cfg(test)]
mod tests;

pub use level::{LOUD, PEAK};
pub use stock::{ALL, Kind, SETS, find, set};

use anyhow::{Result, ensure};
use buf::{Buf, HZ};
use kit::Kit;
use level::Sides;
use skald_sound::clip;

/// Vor einer Schleife, bis alle Filter eingeschwungen sind, und dahinter für die Blende (s)
pub(crate) const EARLY: f32 = 0.3;
pub(crate) const FADE: f32 = 1.0;

/// Was sich einstellen lässt
#[derive(Clone, Debug)]
pub struct Want {
    pub seed: u32,
    /// Länge in Sekunden, ohne Angabe die übliche
    pub secs: Option<f32>,
    /// 0 = weich, 1 = hart
    pub hard: f32,
    /// 1 = üblich, 2 = doppelt so groß: tiefer und länger
    pub size: f32,
    /// 0 = trocken, 1 = Höhle
    pub room: f32,
}
impl Default for Want {
    fn default() -> Self {
        Self { seed: 1, secs: None, hard: 0.5, size: 1.0, room: 0.0 }
    }
}
/// Namen der Dateien, ohne Endung: Mehrere Fassungen heißen `name_1`, `name_2`, die Engine wechselt zwischen ihnen
pub fn files(name: &str, versions: usize) -> Vec<String> {
    if versions < 2 { vec![name.into()] } else { (1..=versions).map(|i| format!("{name}_{i}")).collect() }
}
impl Want {
    pub fn check(&self) -> Result<()> {
        ensure!((0.0..=1.0).contains(&self.hard), "--hard must lie between 0 (soft) and 1 (hard), it is {}", self.hard);
        ensure!((0.25..=4.0).contains(&self.size), "--size must lie between 0.25 and 4, it is {}", self.size);
        ensure!((0.0..=1.0).contains(&self.room), "--room must lie between 0 (dry) and 1 (cave), it is {}", self.room);
        Ok(())
    }
}
/// Fertig zum Schreiben
#[derive(Clone, Debug, PartialEq)]
pub struct Clip {
    /// Ein Kanal oder zwei, 48 kHz
    pub sides: Sides,
    pub looped: bool,
}
impl Clip {
    pub fn secs(&self) -> f32 {
        self.sides[0].len() as f32 / HZ
    }
    fn pairs(&self) -> Vec<[f32; 2]> {
        let (a, b) = (&self.sides[0], &self.sides[self.sides.len() - 1]);
        a.iter().zip(b).map(|(a, b)| [*a, *b]).collect()
    }
    pub fn wav(&self) -> Vec<u8> {
        clip::write_wav(&self.pairs(), self.sides.len())
    }
    /// Etwa ein Zehntel so groß wie WAV
    pub fn opus(&self) -> Result<Vec<u8>> {
        clip::encode(&self.pairs(), self.sides.len(), 80_000 * self.sides.len() as i32)
    }
}
/// Ein eigener Keim für jede Fassung und jede Seite
fn mix(seed: u32, a: u32, b: u32) -> u32 {
    let mut x = seed.wrapping_mul(0x9E37_79B1) ^ a.wrapping_mul(0x85EB_CA77) ^ b.wrapping_mul(0xC2B2_AE3D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^ (x >> 12)
}
impl Kind {
    /// Kürzeste und längste erlaubte Dauer
    pub fn range(&self) -> [f32; 2] {
        if self.looped { [2.0, 120.0] } else { [self.secs * 0.25, self.secs * 4.0] }
    }
    /// Fassung Nummer `version`, ab 0
    pub fn make(&self, w: &Want, version: usize) -> Result<Clip> {
        w.check()?;
        let [lo, hi] = self.range();
        if let Some(s) = w.secs {
            ensure!((lo..=hi).contains(&s), "'{}' can be {lo} to {hi} seconds long, not {s}", self.name);
        }
        let one = |side: u32| self.raw(w, mix(w.seed, version as u32 + 1, side));
        let mut raw = vec![one(0)];
        if self.wide {
            raw.push(one(1));
        }
        let mut sides: Sides = if self.looped {
            raw.into_iter().map(|b| self.close(b, w)).collect()
        } else {
            raw.into_iter().map(|b| b.x).collect()
        };
        if self.wide {
            let n = sides.iter().map(Vec::len).max().unwrap_or(0);
            sides.iter_mut().for_each(|s| s.resize(n, 0.0));
            // Jedes Ohr hört auch ein wenig von der anderen Seite
            let (a, b) = sides.split_at_mut(1);
            for (a, b) in a[0].iter_mut().zip(b[0].iter_mut()) {
                (*a, *b) = (*a * 0.82 + *b * 0.34, *b * 0.82 + *a * 0.34);
            }
        }
        if !self.looped {
            level::trim(&mut sides);
        }
        room::add(&mut sides, w.room, self.looped, mix(w.seed, 77, 0));
        if !self.looped && w.room > 0.0 {
            level::trim(&mut sides);
        }
        level::level(&mut sides, self.looped);
        Ok(Clip { sides, looped: self.looped })
    }
    fn raw(&self, w: &Want, seed: u32) -> Buf {
        let pitch = w.size.powf(-0.6);
        let (secs, time) = match (self.looped, w.secs) {
            (true, s) => (s.unwrap_or(self.secs), 1.0),
            (false, Some(s)) => (self.secs, s / self.secs),
            (false, None) => (self.secs, w.size.powf(0.3)),
        };
        let b = (self.make)(&mut Kit::new(seed, secs, w.hard, time, pitch));
        // Ganz Tiefes hört niemand, es nimmt nur Platz unter der Grenze weg
        Buf { pitch: 1.0, ..b }.high(24.0).bright((w.hard - 0.5) * 16.0)
    }
    /// Aus einem Stück, das länger ist, eine Schleife
    fn close(&self, b: Buf, w: &Want) -> Vec<f32> {
        let from = (EARLY * HZ) as usize;
        let n = (w.secs.unwrap_or(self.secs) * HZ).round() as usize;
        level::lap(&b.x[from..from + n + (FADE * HZ) as usize], n)
    }
}
