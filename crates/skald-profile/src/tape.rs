use crate::{
    Cause, Event, Frame, Rule, causes,
    late::{ENOUGH, LOOK_BACK},
};
use std::collections::VecDeque;

pub const KEEP: usize = 600;
const STUTTERS: usize = 20;
const GAP: u32 = 30;
const REACH: usize = 240;

#[derive(Clone, Debug, PartialEq)]
pub struct Kept {
    pub frame: Frame,
    pub usual_ms: f32,
    pub causes: Vec<Cause>,
}
pub struct Tape {
    pub frames: VecDeque<Frame>,
    pub stutters: VecDeque<Kept>,
    pub found: u32,
    rule: Rule,
    keep: usize,
    count: u64,
    quiet: u32,
    gap: u32,
    worst: f32,
}
impl Tape {
    pub fn new(rule: Rule, keep: usize) -> Self {
        let (frames, stutters) = (VecDeque::with_capacity(keep), VecDeque::new());
        Self { frames, stutters, found: 0, rule, keep: keep.max(1), count: 0, quiet: 0, gap: 0, worst: 0.0 }
    }
    pub fn open(&mut self) -> &mut Frame {
        let old = if self.frames.len() < self.keep { None } else { self.frames.pop_front() };
        let mut f = old.unwrap_or_default();
        f.clear();
        self.count += 1;
        f.nr = self.count;
        self.frames.push_back(f);
        self.frames.back_mut().expect("just pushed")
    }
    pub fn back(&mut self, by: usize) -> Option<&mut Frame> {
        let k = self.frames.len().checked_sub(by + 1)?;
        self.frames.get_mut(k)
    }
    pub fn rest(&mut self) {
        self.quiet = ENOUGH as u32;
        if let Some(f) = self.frames.back_mut() {
            f.rests = true;
        }
    }
    pub fn clear(&mut self) {
        self.frames.clear();
        self.stutters.clear();
        (self.found, self.quiet, self.gap) = (0, 0, 0);
    }
    pub fn event(&mut self, kind: &'static str, what: &str, end: f64, ms: f32, bytes: u64) {
        let begin = end - f64::from(ms) / 1000.0;
        for f in self.frames.iter_mut().rev().take(REACH) {
            if f.at <= end {
                let from = ((begin - f.at) * 1000.0) as f32;
                f.events.push(Event { kind, what: what.into(), from, ms, bytes });
            }
            if f.at <= begin {
                break;
            }
        }
    }
    pub fn judge(&mut self, by: usize) -> Option<&Kept> {
        if self.quiet > 0 {
            self.quiet -= 1;
            return None;
        }
        self.gap = self.gap.saturating_sub(1);
        let k = self.frames.len().checked_sub(by + 1)?;
        let f = &self.frames[k];
        if f.rests || self.gap > 0 && f.ms < self.worst * 2.0 {
            return None;
        }
        let near = || self.frames.range(k.saturating_sub(LOOK_BACK)..k).filter(|f| !f.rests);
        let usual_ms = self.rule.usual(f.ms, near())?;
        let causes = causes(f, usual_ms, &near().collect::<Vec<_>>());
        let kept = Kept { frame: f.clone(), usual_ms, causes };
        (self.gap, self.worst, self.found) = (GAP, f.ms, self.found + 1);
        if self.stutters.len() == STUTTERS {
            self.stutters.pop_front();
        }
        self.stutters.push_back(kept);
        self.stutters.back()
    }
}
