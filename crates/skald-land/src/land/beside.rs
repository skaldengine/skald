use super::Land;
use crate::{line::Line, spread::Spread};
use glam::Vec2;
use rayon::prelude::*;

const REACHES: [f32; 3] = [6.0, 24.0, 96.0];

impl Land {
    pub fn beside(&self, p: Vec2, reach: f32) -> impl DoubleEndedIterator<Item = &Line> {
        let few = self.near.iter().find(|n| reach <= n.0).map(|n| n.1.at(p));
        let all = if few.is_some() { 0..0 } else { 0..self.lines.len() };
        few.unwrap_or_default().iter().map(|i| *i as usize).chain(all).map(move |i| &self.lines[i])
    }
    pub fn rivers_at(&self, p: Vec2) -> impl Iterator<Item = (usize, &Line)> {
        self.streams.at(p).iter().map(move |i| (*i as usize - self.roads, &self.lines[*i as usize]))
    }
    pub(crate) fn verge(&self) -> f32 {
        self.verge
    }
    pub(super) fn sort_lines(&mut self) {
        let wide = |l: &Line| l.desc.shoulder().max(0.0) + l.desc.clear.max(0.0);
        self.verge = self.lines.iter().map(wide).fold(0.0, f32::max);
        let lines = &self.lines;
        let rests = lines[..self.roads].iter().enumerate().filter(|l| l.1.desc.rests());
        self.rests = Spread::of(rests.map(|(i, l)| (i, &l.way, l.widest * 0.5)));
        let one = |reach: &f32| {
            (*reach, Spread::of(lines.iter().enumerate().map(|(i, l)| (i, &l.way, l.widest * 0.5 + reach))))
        };
        self.near = REACHES.par_iter().map(one).collect();
    }
}
