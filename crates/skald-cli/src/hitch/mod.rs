//! Ruckler aufzeichnen: Braucht ein Bild deutlich länger als die davor, bleiben die letzten fünf Sekunden als Ordner
//! liegen: Zeiten jedes Bildes, was nebenher lief, das Bild selbst und eine Aufzeichnung, die dorthin zurückführt.
//! Das Beobachten kostet je Bild einige µs, das Speichern geschieht auf einem eigenen Thread.
mod cause;
mod folder;
pub mod list;
pub mod log;
pub mod report;

use crate::session::Session;
use folder::Job;
use log::{Log, median};
use std::path::PathBuf;

/// So viele Sekunden hängen an einem Ruckler
const SECONDS: f32 = 5.0;
/// Ein Bild ruckelt, wenn es um diesen Faktor und um so viele ms länger steht als üblich
const TIMES: f32 = 1.6;
const MORE_MS: f32 = 6.0;
/// Nach dem Laden, Warten oder einem Befehl zählen so viele Bilder nicht
const SETTLE: u32 = 30;
/// Nach einem Ruckler zählt so viele Bilder lang nur einer, der mehr als doppelt so lang ist
const GAP: u32 = 120;

pub struct Recorder {
    dir: PathBuf,
    log: Log,
    /// So viele Bilder zählen noch nicht
    quiet: u32,
    /// Danach so viele Bilder nur schlimmere als dieser (ms)
    gap: u32,
    last: f32,
    job: Option<Job>,
    /// Alle Ruckler dieses Laufs, auch die nicht gespeicherten
    pub count: u32,
}
impl Recorder {
    /// `dir`: Ordner für die Funde
    pub fn new(dir: PathBuf) -> Self {
        Self { dir, log: Log::default(), quiet: SETTLE, gap: 0, last: 0.0, job: None, count: 0 }
    }
    /// Das nächste Bild steht absichtlich: Befehl, Neuladen, anderes Fenster
    pub fn skip(&mut self) {
        self.log = Log::default();
        self.quiet = self.quiet.max(SETTLE);
    }
    /// Nach jedem Bild. `real`: Abstand zum vorigen in ms
    pub fn frame(&mut self, s: &Session, real: f32) {
        if s.paused || s.error.is_some() || s.e.is_waiting() {
            return self.skip();
        }
        self.log.push(s, real);
        self.log.trim(SECONDS);
        if let Some(j) = &mut self.job
            && j.collect(s)
        {
            self.job = None;
        }
        if self.quiet > 0 {
            self.quiet -= 1;
            return;
        }
        self.gap = self.gap.saturating_sub(1);
        let Some(k) = self.log.settled() else { return };
        let Some(usual) = late(self.log.frames.iter().map(|f| f.real), k) else { return };
        let now = self.log.frames[k].real;
        if self.gap > 0 && now < self.last * 2.0 {
            return;
        }
        self.count += 1;
        (self.gap, self.last) = (GAP, now);
        if self.job.is_some() {
            return;
        }
        match Job::begin(&self.dir, s, &self.log, k, usual) {
            Ok(j) => self.job = Some(j),
            Err(e) => ::log::warn!("The hitch could not be recorded: {e:#}"),
        }
    }
}

/// Ruckelt Bild `k`? Dann der übliche Abstand der Bilder davor
fn late(real: impl ExactSizeIterator<Item = f32> + Clone, k: usize) -> Option<f32> {
    let now = real.clone().nth(k)?;
    // Bei 100 Bildern je Sekunde ist nichts davon zu sehen
    if now < 1000.0 / 60.0 || k < 20 {
        return None;
    }
    let mid = median(real.skip(k.saturating_sub(120)).take(k.min(120)));
    (now > mid * TIMES && now > mid + MORE_MS).then_some(mid)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(v: &[f32], k: usize) -> Option<f32> {
        late(v.iter().copied(), k)
    }
    #[test]
    fn finds_only_what_one_can_see() {
        let mut v = vec![16.6; 60];
        assert_eq!(at(&v, 50), None);
        v[50] = 24.0;
        assert_eq!(at(&v, 50), None, "less than one and a half frames");
        v[50] = 34.0;
        assert_eq!(at(&v, 50), Some(16.6));
        assert_eq!(at(&v, 49), None);
        // Dauerhaft langsam ist kein Ruckler
        assert_eq!(at(&[40.0; 60], 50), None);
        let mut fast = vec![4.0; 60];
        fast[50] = 11.0;
        assert_eq!(at(&fast, 50), None, "still faster than the screen");
    }
}
