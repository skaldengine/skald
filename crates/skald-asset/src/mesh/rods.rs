use super::{
    MAX_T, MAX_V,
    facing::packed,
    fill::{Fill, Part},
    foliage::by_place,
    hierarchy::{Coarse, split},
};
use glam::Vec3;
use meshopt::VertexDataAdapter;
use rayon::prelude::*;
use rod::{Rod, SIDES, STEPS, places};
use std::collections::BTreeMap;

mod choice;
mod rod;

const MANY: usize = 24;
const TRUNK: f32 = 0.1;
const LEFT: f32 = 0.85;
const HALF: f32 = 0.5;
const NEXT: usize = 64;
const NONE: u32 = u32::MAX;

pub(super) struct Rods<'a> {
    fill: &'a Fill<'a>,
    vd: &'a VertexDataAdapter<'a>,
    all: Vec<Option<Rod>>,
    parent: Vec<u32>,
    kids: Vec<Vec<u32>>,
    mids: Vec<Vec3>,
    stands: Vec<f32>,
    stood: Vec<bool>,
    gone: Vec<f32>,
}

impl<'a> Rods<'a> {
    pub fn new(fill: &'a Fill<'a>, vd: &'a VertexDataAdapter<'a>, on: bool) -> Self {
        let whole: f32 = fill.parts.iter().map(|p| p.size.volume).sum();
        let one = |p| Some(p).filter(|p: &&Part| p.size.volume <= whole * TRUNK);
        let mut all: Vec<Option<Rod>> =
            if on { fill.parts.par_iter().map(|p| Rod::of(one(p)?, fill)).collect() } else { vec![] };
        if all.iter().flatten().count() < MANY {
            all.clear();
        }
        let mids: Vec<Vec3> = fill.parts.iter().map(|p| p.mid).collect();
        let parent = parents(&all, &mids);
        let mut kids = vec![vec![]; all.len()];
        for (k, p) in parent.iter().enumerate().filter(|(_, p)| **p != NONE) {
            kids[*p as usize].push(k as u32);
        }
        let stands = fill.parts.iter().map(|p| p.size.area).collect();
        let n = fill.parts.len();
        Self { fill, vd, all, parent, kids, mids, stands, stood: vec![false; n], gone: vec![0.0; n] }
    }

    pub fn stand(&mut self, new: &[(u32, f32)], err: f32) {
        for (k, area) in new {
            (self.stands[*k as usize], self.stood[*k as usize]) = (*area, *area > 0.0);
        }
        for (k, _) in new {
            if !self.stood[*k as usize] {
                self.leave(*k, err);
            }
        }
    }

    pub fn apart(&self, from: &[u32]) -> Option<Vec<u32>> {
        let stood = |t: &[u32]| self.stood.get(self.fill.part(t) as usize) == Some(&true);
        let any = !self.all.is_empty() && from.chunks_exact(3).any(stood);
        any.then(|| from.chunks_exact(3).filter(|t| !stood(t)).flatten().copied().collect())
    }

    pub fn lost(&self, from: &[u32], to: &[u32]) -> f32 {
        if self.all.is_empty() {
            return 0.0;
        }
        let areas = |idx: &[u32]| {
            let mut out: BTreeMap<u32, (f32, usize)> = BTreeMap::new();
            for t in idx.chunks_exact(3).filter(|t| self.rod(self.fill.part(t)).is_none()) {
                let sum = out.entry(self.fill.part(t)).or_default();
                *sum = (sum.0 + self.left([t].into_iter()), sum.1 + 1);
            }
            out
        };
        let now = areas(to);
        let large = |k: u32| self.fill.parts.get(k as usize).is_some_and(|p| p.idx.len() > MAX_T * 3);
        let gone = areas(from).into_iter().filter_map(|(k, (a, tris))| {
            let b = now.get(&k).map_or(0.0, |n| n.0);
            let last = from.len() <= MAX_T * 3 || large(k) && (tris <= MAX_T || b < a * HALF);
            (last && b < a * LEFT).then(|| (a - b).sqrt() * 0.5)
        });
        gone.fold(0.0, f32::max)
    }

    fn rod(&self, k: u32) -> Option<&Rod> {
        self.all.get(k as usize)?.as_ref()
    }

    pub fn instead(&self, from: &[u32], all: &[u32], made: Option<&Coarse>, own: ([f32; 4], f32)) -> Option<Coarse> {
        if self.all.is_empty() {
            return None;
        }
        let floor = made.map_or(own.1, |c| c.err);
        let mut here: BTreeMap<u32, u32> = BTreeMap::new();
        from.chunks_exact(3).for_each(|t| *here.entry(self.fill.part(t)).or_default() += 1);
        let thin = |k: u32| self.rod(k).is_some_and(|r| r.wide <= floor);
        here.retain(|k, n| thin(*k) && all[*k as usize] == *n);
        if here.is_empty() {
            return None;
        }
        let mine = |t: &[u32]| here.contains_key(&self.fill.part(t));
        let to: Vec<u32> = made.map_or_else(|| from.to_vec(), Coarse::idx);
        let mut moved = made.map_or_else(Vec::new, |c| c.moved.clone());
        let want: f32 = here.keys().map(|k| self.stands[*k as usize]).sum();
        if made.is_some() && self.filled(to.chunks_exact(3).filter(|t| mine(t)), &moved) > want * LEFT {
            return None;
        }
        let rest: Vec<u32> = to.chunks_exact(3).filter(|t| !mine(t)).flatten().copied().collect();
        let budget = (here.values().sum::<u32>() as usize / 2).max(SIDES * 2);
        let mut order: Vec<u32> = here.keys().copied().collect();
        by_place(&mut order, &self.mids);
        let best = self.best(&order, budget, floor)?;
        if (rest.len() + best.tris * 3) as f32 > from.len() as f32 * 0.85 {
            return None;
        }
        moved.retain(|(i, _)| !here.contains_key(&self.fill.part(&[*i])));
        let mut parts = if rest.is_empty() { vec![] } else { split(&rest, self.vd) };
        let mut stands: Vec<(u32, f32)> = here.keys().map(|k| (*k, 0.0)).collect();
        let (mut idx, mut verts, mut tints) = (vec![], 0, BTreeMap::new());
        for (k, step) in &best.kept {
            let (rod, many) = (self.rod(*k)?, SIDES * STEPS[*step] + 1);
            if verts + many > MAX_V {
                parts.extend(packed(&idx));
                (idx, verts) = (vec![], 0);
            }
            let drawn = rod.draw(*step, best.more, places(&self.fill.parts[*k as usize], self.fill), self.fill)?;
            idx.extend(drawn.idx);
            moved.extend(drawn.moved);
            tints.extend(drawn.tints);
            verts += many;
            stands.push((*k, rod.own + best.more * rod.lays[*step].grows));
        }
        parts.extend(packed(&idx));
        Some(Coarse { parts, sphere: own.0, err: best.err * 1.0001 + 1e-7, moved, tints, stands })
    }

    fn left<'b>(&self, tris: impl Iterator<Item = &'b [u32]>) -> f32 {
        self.filled(tris, &[])
    }
    fn filled<'b>(&self, tris: impl Iterator<Item = &'b [u32]>, moved: &[(u32, Vec3)]) -> f32 {
        let now: BTreeMap<u32, Vec3> = moved.iter().copied().collect();
        let at = |i: u32| now.get(&i).copied().unwrap_or(self.fill.verts[i as usize].pos.into());
        tris.map(|t| (at(t[1]) - at(t[0])).cross(at(t[2]) - at(t[0])).length() * 0.5).sum()
    }
}

fn parents(all: &[Option<Rod>], mids: &[Vec3]) -> Vec<u32> {
    let mut order: Vec<u32> = (0..all.len() as u32).filter(|k| all[*k as usize].is_some()).collect();
    by_place(&mut order, mids);
    let rod = |k: &u32| all[*k as usize].as_ref();
    let near: Vec<(Vec3, Vec3, &[u32])> = order
        .chunks(NEXT)
        .map(|some| {
            let boxes = some.iter().filter_map(rod).map(Rod::bounds);
            let (lo, hi) = boxes.fold((Vec3::MAX, Vec3::MIN), |(l, h), (lo, hi)| (l.min(lo), h.max(hi)));
            (lo, hi, some)
        })
        .collect();
    let holder = |(k, r): (usize, &Option<Rod>)| {
        let Some(r) = r else { return NONE };
        let touches = |lo: Vec3, hi: Vec3| r.ends().iter().any(|p| p.cmpge(lo).all() && p.cmple(hi).all());
        let holds = |j: u32| {
            let o = rod(&j).filter(|o| (o.wide, k as u32) > (r.wide, j))?;
            let (lo, hi) = o.bounds();
            touches(lo, hi).then(|| o.holds(r)).flatten().map(|d| (d, j))
        };
        let boxes = near.iter().filter(|(lo, hi, _)| touches(*lo, *hi));
        let some = boxes.flat_map(|(_, _, some)| some.iter().filter_map(|j| holds(*j)));
        some.min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map_or(NONE, |b| b.1)
    };
    all.par_iter().enumerate().map(holder).collect()
}
