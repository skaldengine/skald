use crate::Raw;
use std::collections::VecDeque;

const KEPT: f64 = 0.5;
const STILL: f32 = 1.0;
const HOLE: f64 = 0.04;
const EDGE: f64 = 1e-6;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Helm {
    pub axis: usize,
    pub left: f32,
    pub right: f32,
    pub range: f32,
    pub invert: bool,
}
impl Helm {
    pub(crate) fn rises(&self) -> f32 {
        if (self.right > self.left) != self.invert { 1.0 } else { -1.0 }
    }
    pub(crate) fn degrees(&self, r: &Raw) -> f32 {
        let v = r.axes.get(self.axis).copied().unwrap_or(0.5);
        (v - (self.left + self.right) * 0.5) / (self.right - self.left).abs().max(0.02) * self.range
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Track {
    all: VecDeque<(f64, f32)>,
    hole: f64,
}
impl Default for Track {
    fn default() -> Self {
        Self { all: VecDeque::new(), hole: f64::NEG_INFINITY }
    }
}
impl Track {
    pub fn see(&mut self, now: f64, degrees: f32, late: bool) {
        if late || self.all.back().is_some_and(|s| now - s.0 > HOLE) {
            self.hole = now;
        }
        if late {
            return;
        }
        self.all.push_back((now, degrees));
        while self.all.front().is_some_and(|s| s.0 < now - KEPT) {
            self.all.pop_front();
        }
    }
    pub fn clear(&mut self) {
        *self = Self::default();
    }
    pub fn holed(&self, since: f64) -> bool {
        self.hole >= since
    }
    pub fn clean(&self, now: f64) -> bool {
        now - self.hole >= HOLE - EDGE
    }
    pub fn at(&self) -> f32 {
        self.all.back().map_or(0.0, |s| s.1)
    }
    pub fn speed(&self, from: f64, to: f64) -> f32 {
        let two = self.all.iter().rev().filter(|s| s.0 <= to + EDGE).nth(1);
        let from = two.map_or(from, |s| s.0.min(from));
        let all = || self.all.iter().filter(|s| (from - EDGE..=to + EDGE).contains(&s.0));
        let n = all().count();
        if n < 2 {
            return 0.0;
        }
        let when = all().map(|s| s.0).sum::<f64>() / n as f64;
        let mid = all().map(|s| s.1 as f64).sum::<f64>() / n as f64;
        let wide = all().map(|s| (s.0 - when).powi(2)).sum::<f64>();
        let rise = all().map(|s| (s.0 - when) * (s.1 as f64 - mid)).sum::<f64>();
        if wide > 0.0 { (rise / wide) as f32 } else { 0.0 }
    }
    pub fn still(&self, now: f64, span: f64) -> bool {
        let long = self.all.front().is_some_and(|s| s.0 <= now - span);
        let all = self.all.iter().filter(|s| s.0 >= now - span).map(|s| s.1);
        let (lo, hi) = all.fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)));
        long && self.clean(now) && lo <= hi && hi - lo <= STILL
    }
}
