mod cause;
mod folder;
pub mod list;
pub mod log;
pub mod report;

use crate::session::Session;
use folder::Job;
use log::{Log, median};
use std::path::PathBuf;

const SECONDS: f32 = 5.0;
const TIMES: f32 = 1.6;
const MORE_MS: f32 = 6.0;
const SETTLE: u32 = 30;
const GAP: u32 = 120;

pub struct Recorder {
    dir: PathBuf,
    log: Log,
    quiet: u32,
    gap: u32,
    last: f32,
    job: Option<Job>,
    pub count: u32,
}
impl Recorder {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir, log: Log::default(), quiet: SETTLE, gap: 0, last: 0.0, job: None, count: 0 }
    }
    pub fn skip(&mut self) {
        self.log = Log::default();
        self.quiet = self.quiet.max(SETTLE);
    }
    pub fn frame(&mut self, s: &Session, real: f32) {
        if s.paused || s.e.is_stopped() || s.error.is_some() || s.e.is_waiting() {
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

fn late(real: impl ExactSizeIterator<Item = f32> + Clone, k: usize) -> Option<f32> {
    let now = real.clone().nth(k)?;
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
        assert_eq!(at(&[40.0; 60], 50), None);
        let mut fast = vec![4.0; 60];
        fast[50] = 11.0;
        assert_eq!(at(&fast, 50), None, "still faster than the screen");
    }
}
