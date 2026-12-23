//! Lange Klänge während des Spielens entpacken: ein Thread füllt Ringspeicher, der Mischer leert sie.
//! Ohne Ausgabegerät füllt sie derselbe Thread, der den Ton abholt. So ist jede Aufnahme gleich.
use super::{Coded, Reader};
use anyhow::Result;
use rtrb::{Consumer, Producer, RingBuffer};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

/// Vorrat je Klang in Abtastungen (0,34 s)
const AHEAD: usize = 16384;

/// Das Ende im Mischer
pub struct Stream {
    rx: Consumer<[f32; 2]>,
    done: Arc<AtomicBool>,
    begun: bool,
}
impl Stream {
    /// Genug da, um zu beginnen?
    pub fn ready(&mut self) -> bool {
        self.begun |= self.rx.slots() >= AHEAD / 3 || self.done.load(Ordering::Acquire);
        self.begun
    }
    /// Füllt `out`, so weit es geht. Rückgabe: wie viel kam, und ob danach noch etwas kommt
    pub fn take(&mut self, out: &mut [[f32; 2]]) -> (usize, bool) {
        // Erst fragen, dann lesen: Was danach noch hineinkommt, zählt beim nächsten Mal
        let done = self.done.load(Ordering::Acquire);
        let n = self.rx.slots().min(out.len());
        if let Ok(c) = self.rx.read_chunk(n) {
            let (a, b) = c.as_slices();
            out[..a.len()].copy_from_slice(a);
            out[a.len()..n].copy_from_slice(b);
            c.commit_all();
        }
        (n, !done || n == out.len())
    }
}
/// Das Ende, das entpackt
pub struct Job {
    r: Reader,
    tx: Producer<[f32; 2]>,
    done: Arc<AtomicBool>,
    rest: Vec<[f32; 2]>,
    used: usize,
}
/// Klang öffnen. Der Auftrag muss danach in [`Streams`]
pub fn open(c: &Arc<Coded>, looped: bool, from: usize) -> Result<(Stream, Job)> {
    let mut r = Reader::new(c.clone())?;
    r.looped = looped;
    if from > 0 {
        r.seek(from)?;
    }
    let (tx, rx) = RingBuffer::new(AHEAD);
    let done = Arc::new(AtomicBool::new(false));
    let job = Job { r, tx, done: done.clone(), rest: vec![], used: 0 };
    Ok((Stream { rx, done, begun: false }, job))
}
/// Alle Klänge, die gerade entpackt werden
#[derive(Default)]
pub struct Streams(Vec<Job>);
impl Streams {
    pub fn add(&mut self, j: Job) {
        self.0.push(j);
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// Vorräte auffüllen
    pub fn fill(&mut self) {
        self.0.retain_mut(|j| {
            // Ein Entpacker, der abstürzt, beendet nur seinen Klang und nicht alle
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| j.fill()));
            r.unwrap_or_else(|_| {
                log::warn!("A sound broke off: its content is damaged");
                false
            })
        });
    }
}
impl Drop for Job {
    /// Wie auch immer er endet, der Mischer wartet nicht weiter
    fn drop(&mut self) {
        self.done.store(true, Ordering::Release);
    }
}
impl Job {
    /// `false`: fertig, oder niemand hört mehr zu
    fn fill(&mut self) -> bool {
        while !self.tx.is_abandoned() {
            let part = &self.rest[self.used..];
            let n = part.len().min(self.tx.slots());
            if let Ok(c) = self.tx.write_chunk_uninit(n) {
                self.used += c.fill_from_iter(part[..n].iter().copied());
            }
            if self.used < self.rest.len() {
                return true;
            }
            self.used = 0;
            self.rest.clear();
            match self.r.more(&mut self.rest) {
                Ok(go_on) if go_on || !self.rest.is_empty() => {}
                Ok(_) => break,
                Err(e) => {
                    log::warn!("A sound broke off: {e:#}");
                    break;
                }
            }
        }
        false
    }
}
