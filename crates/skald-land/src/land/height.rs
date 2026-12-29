use super::{Land, bank::Hold, beyond::banks};
use crate::{desc::LayerKind, line::Line, mask::Setting, noise::smooth, shape::carve};
use glam::Vec2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    Walk,
    Draw,
}
const RETURN: f32 = 900.0;

impl Land {
    pub fn height(&self, p: Vec2, least: f32, to: Use) -> f32 {
        self.height_below(usize::MAX, p, least, to)
    }
    pub(super) fn height_below(&self, line: usize, p: Vec2, least: f32, to: Use) -> f32 {
        let h = self.soil(p, least);
        self.lay(line, p, h, least, to)
    }
    pub(super) fn soil(&self, p: Vec2, least: f32) -> f32 {
        let mut h = self.rough(p, least);
        let s = Setting { volumes: &[], ..self.setting() };
        for l in &self.late {
            let new = l.apply(p, h, least, &s);
            let k = if matches!(l.d.kind, LayerKind::Rough | LayerKind::Crags) {
                banks(self.shore.as_ref(), p)
            } else {
                1.0
            };
            h += (new - h) * k;
        }
        self.beds(p, h, false)
    }
    fn beds(&self, p: Vec2, h: f32, valley: bool) -> f32 {
        let bed = |h: f32, l: &Line| match &l.river {
            Some(r) => carve(p, h, l, r, valley, self.shore.as_ref().map_or(f32::MAX, |s| s.linear(p))),
            None => h,
        };
        if valley {
            return self.lines[self.roads..].iter().rev().fold(h, bed);
        }
        self.streams.at(p).iter().rev().fold(h, |h, i| bed(h, &self.lines[*i as usize]))
    }
    fn rough(&self, p: Vec2, least: f32) -> f32 {
        if self.field.covers(p) {
            return self.field.cubic(p);
        }
        let q = p.clamp(Vec2::splat(self.field.lo), Vec2::splat(self.field.hi()));
        let own = self.outside(p, least);
        let far = p.distance(q);
        if far >= RETURN {
            return own;
        }
        own + (self.field.cubic(q) - self.outside(q, least)) * (1.0 - smooth(0.0, RETURN, far))
    }
    fn outside(&self, p: Vec2, least: f32) -> f32 {
        let h = match self.far.as_ref().filter(|f| f.covers(p)) {
            Some(f) => f.cubic(p),
            None => {
                let s = Setting { field: None, far: None, maps: None, volumes: &[], ..self.setting() };
                self.early.iter().fold(self.desc.base, |h, l| l.apply(p, h, least, &s))
            }
        };
        self.beds(p, h, true)
    }
    fn lay(&self, below: usize, p: Vec2, mut h: f32, least: f32, to: Use) -> f32 {
        let mut sink = 0.0f32;
        let laid = self.laid.at(p).iter().map(|i| *i as usize).take_while(|i| *i < below);
        for l in laid.map(|i| &self.lines[i]) {
            if least <= l.widest + l.desc.blend {
                let mut on = 0.0;
                let b = l.shape(p, h, least, || {
                    let hold = self.held(l, p);
                    on = hold.on;
                    hold
                });
                h += (b.y - h) * (1.0 - on);
                sink = sink.max(b.sink);
            }
        }
        if to == Use::Draw { h - sink.max(self.dent(p, least)) } else { h }
    }
    fn dent(&self, p: Vec2, least: f32) -> f32 {
        let near = self.rests.at(p).iter().map(|i| &self.lines[*i as usize]);
        near.filter(|l| least <= l.widest + l.desc.blend).map(|l| l.dent(p, least)).fold(0.0, f32::max)
    }
    pub(crate) fn on_ground(&self, l: &Line, p: Vec2) -> f32 {
        let under = self.laid.at(p).iter().map(|i| self.lines[*i as usize].under(p)).fold(0.0, f32::max);
        self.height(p, self.desc.cell, Use::Walk) + l.desc.lift - under
    }
    pub(crate) fn held(&self, l: &Line, p: Vec2) -> Hold {
        let (mut all, mut sum) = (Hold::default(), 0.0);
        for o in l.yields.iter().filter_map(|i| self.lines[*i].holds(p)) {
            (all.y, sum) = (all.y + o.y * o.near, sum + o.near);
            (all.near, all.on) = (all.near.max(o.near), all.on.max(o.on));
        }
        Hold { y: if sum > 0.0 { all.y / sum } else { 0.0 }, ..all }
    }
}
