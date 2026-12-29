use super::{Land, Sources, Use, again::Past, trail::join};
use crate::{
    line::Line,
    spread::Spread,
    way::{Meet, Way},
};
use anyhow::Result;
use glam::Vec2;
use rayon::prelude::*;
use std::ops::Range;

const FEW: usize = 64;

fn span(l: &Line) -> f32 {
    l.reach().max(l.widest * 0.5 + 1.0)
}

impl Land {
    pub(super) fn lay_lines(&mut self, from: &Sources, old: Option<&Self>) -> Result<()> {
        let shaped = self.lines[..self.roads].iter().enumerate().filter(|l| l.1.desc.shape() > 0.0);
        self.laid = Spread::of(shaped.map(|(i, l)| (i, &l.way, span(l))));
        let past = old.and_then(|o| Past::new(o, self));
        let mut next = 0;
        while next < self.roads {
            let seeks = |l: &Line| l.desc.find && !self.runs.contains_key(&l.name);
            let end = (next..self.roads).find(|i| seeks(&self.lines[*i])).unwrap_or(self.roads);
            self.lay_some(next..end, past.as_ref())?;
            if end < self.roads {
                let d = self.lines[end].desc.clone();
                let knots = self.trail(end, &d, from)?;
                let l = Line::new(&d.name, d.kind, Way::flat(&d, &knots)?, d.clone());
                if l.desc.shape() > 0.0 {
                    self.laid.add(end, &l.way, span(&l));
                }
                self.lines[end] = l;
                self.lay_some(end..end + 1, past.as_ref())?;
            }
            next = end + 1;
        }
        Ok(())
    }
    fn lay_some(&mut self, all: Range<usize>, past: Option<&Past>) -> Result<()> {
        let asks = |i: usize| Ok((self.below(i), self.line_text(i)?));
        let asked: Vec<Result<(Vec<usize>, u64)>> = all.clone().into_par_iter().map(asks).collect();
        let (mut below, mut known, mut waves): (Vec<_>, Vec<_>, Vec<Vec<usize>>) = (vec![], vec![], vec![]);
        let mut wave = vec![0; all.len()];
        for (i, one) in all.clone().zip(asked) {
            let (under, text) = one?;
            self.prints.push(self.line_print(text, &under));
            if let Some(l) = past.and_then(|p| p.line(&self.lines[i].name, self.prints[i])) {
                known.push((i, l));
            } else {
                let last = under.iter().filter(|j| **j >= all.start).map(|j| wave[*j - all.start]).max();
                let own = last.unwrap_or(0);
                if waves.len() <= own {
                    waves.resize_with(own + 1, Vec::new);
                }
                waves[own].push(i);
                wave[i - all.start] = own + 1;
            }
            below.push(under);
        }
        self.again += known.len();
        known.into_iter().for_each(|(i, l)| self.lines[i] = l);
        for w in waves {
            let done: Vec<Result<Line>> = w.par_iter().map(|i| self.lay_one(*i, &below[*i - all.start])).collect();
            for (i, l) in w.into_iter().zip(done) {
                self.lines[i] = l?;
            }
        }
        Ok(())
    }
    fn below(&self, i: usize) -> Vec<usize> {
        let l = &self.lines[i];
        let half = l.widest * 0.5 + 1.0;
        let near = l.way.circles().flat_map(|(mid, r)| self.laid.around(mid, r + half));
        let mut all: Vec<usize> = near.map(|j| j as usize).filter(|j| *j < i).collect();
        all.sort_unstable();
        all.dedup();
        all.retain(|j| self.lines[*j].way.comes_near_way(&l.way, half + span(&self.lines[*j])));
        all
    }
    fn lay_one(&self, i: usize, below: &[usize]) -> Result<Line> {
        let l = &self.lines[i];
        let shapes = l.desc.shape() > 0.0;
        let knots = l.desc.knots()?;
        let knots = self.runs.get(&l.name).map_or_else(|| knots.clone(), |runs| join(&l.desc, &knots, runs));
        let height = |p: Vec2| self.height_below(i, p, 0.5, Use::Walk);
        let over = |p: Vec2| self.water(p).or_else(|| self.water_beside(p));
        let ground = |p: &Vec2| {
            let h = height(*p);
            if shapes { over(*p).map_or(h, |w| h.max(w + 1.4)) } else { h }
        };
        let grounds = |line: &[Vec2]| line.par_iter().with_min_len(FEW).map(ground).collect();
        let mut way = Way::through(&l.desc, &knots, grounds)?;
        let mut yields = vec![];
        if shapes && knots.iter().all(|k| k.y.is_none()) {
            yields = self.meet(&mut way, l.desc.lift, below);
        }
        let mut l = Line { yields, ..Line::new(&l.name, l.kind, way, l.desc.clone()) };
        if shapes {
            l.folds = l.turns_back();
            l.bridges = bridges(&l.way, |p| over(p).is_some_and(|w| height(p) < w + 0.1));
        }
        Ok(l)
    }
    fn meet(&self, way: &mut Way, lift: f32, below: &[usize]) -> Vec<usize> {
        let (mut marks, mut yields) = (vec![], vec![]);
        let half = way.widest() * 0.5;
        let wide = |l: &&Line| l.desc.shape() > 0.0 && l.widest >= half;
        for (i, l) in below.iter().map(|i| (*i, &self.lines[*i])).filter(|l| wide(&l.1)) {
            for m in way.meets(&l.way) {
                if !way.is_marked(&marks, m.s) {
                    marks.push(Meet { y: m.y - l.desc.lift + lift, ..m });
                    yields.push(i);
                }
            }
        }
        way.pull(&marks);
        yields.dedup();
        yields
    }
    fn water_beside(&self, p: Vec2) -> Option<f32> {
        [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y].iter().find_map(|d| self.water(p + *d * 1.5))
    }
}
fn bridges(way: &Way, wet: impl Fn(Vec2) -> bool + Sync) -> Vec<[f32; 2]> {
    let is_wet = |k: usize| {
        let p = way.at(k as f32);
        let side = Vec2::new(p.right.x, p.right.z) * p.width * 0.5;
        let at = Vec2::new(p.pos.x, p.pos.z);
        [at, at + side, at - side].into_iter().any(&wet)
    };
    let count = (way.length() / 1.0) as usize;
    let all: Vec<bool> = (0..count + 1).into_par_iter().with_min_len(FEW).map(is_wet).collect();
    let mut out: Vec<[f32; 2]> = vec![];
    for s in all.iter().enumerate().filter(|w| *w.1).map(|w| w.0 as f32) {
        match out.last_mut() {
            Some(b) if s - b[1] < 8.0 => b[1] = s + 1.5,
            _ => out.push([(s - 1.5).max(0.0), s + 1.5]),
        }
    }
    out
}
