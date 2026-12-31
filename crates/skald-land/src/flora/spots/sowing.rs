use super::{Flora, Spot, third};
use crate::{
    land::Land,
    noise::{hash, next},
};
use glam::Vec2;
use std::collections::HashMap;

pub(super) type Area = (Vec2, Vec2);

pub(super) struct Sowing<'a> {
    flora: &'a Flora,
    land: &'a Land,
    areas: Vec<Option<Area>>,
    known: Vec<Option<Vec<Spot>>>,
}
fn grown((lo, hi): Area, step: f32, far: f32) -> Area {
    (lo - step - far, hi + step + far)
}
fn lies(s: &Spot, (lo, hi): Area) -> bool {
    !(s.p.cmplt(lo).any() || s.p.cmpge(hi).any())
}
#[cfg(test)]
thread_local! {
    pub(super) static TRIED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
fn tried(_places: usize) {
    #[cfg(test)]
    TRIED.with(|t| t.set(t.get() + _places));
}
impl Flora {
    fn parent(&self, k: usize) -> Option<(usize, f32)> {
        let kind = &self.kinds[k];
        kind.of.map(|o| (o, kind.desc.within[1] * self.kinds[o].desc.scale[1]))
    }
    pub(in crate::flora) fn is_steady(&self, k: usize) -> bool {
        let kind = &self.kinds[k];
        self.parent(k).is_none_or(|(o, far)| far >= kind.desc.within[1] && self.kinds[o].steady)
            && kind.shy.iter().all(|(o, _)| self.kinds[*o].steady)
    }
}
impl<'a> Sowing<'a> {
    pub fn new(flora: &'a Flora, land: &'a Land, wanted: &[usize], area: Area) -> Self {
        let count = flora.kinds.len();
        let mut areas = vec![None; count];
        wanted.iter().for_each(|k| areas[*k] = Some(area));
        for (k, kind) in flora.kinds.iter().enumerate().rev() {
            let Some(own) = areas[k] else { continue };
            for (o, far) in kind.shy.iter().copied().chain(flora.parent(k)) {
                let (lo, hi) = grown(own, kind.desc.spacing, far);
                areas[o] = Some(areas[o].map_or((lo, hi), |a: Area| (a.0.min(lo), a.1.max(hi))));
            }
        }
        Self { flora, land, areas, known: vec![None; count] }
    }
    pub fn spots(&mut self, k: usize, area: Area) -> Vec<Spot> {
        let Some(whole) = self.areas[k].filter(|_| self.flora.kinds[k].steady) else {
            return self.work_out(k, area);
        };
        if self.known[k].is_none() {
            self.known[k] = Some(self.work_out(k, whole));
        }
        self.known[k].iter().flatten().filter(|s| lies(s, area)).copied().collect()
    }
    fn work_out(&mut self, k: usize, (lo, hi): Area) -> Vec<Spot> {
        let (flora, land) = (self.flora, self.land);
        let kind = &flora.kinds[k];
        let step = kind.desc.spacing;
        let (a, b) = ((lo / step).floor().as_ivec2() - 1, (hi / step).floor().as_ivec2() + 1);
        let parents =
            flora.parent(k).map(|(o, far)| Near::new(self.spots(o, grown((lo, hi), step, far)), far.max(0.5)));
        if parents.as_ref().is_some_and(|p| p.cells.is_empty()) {
            return vec![];
        }
        let shy = kind.shy.iter().map(|(o, d)| Near::new(self.spots(*o, grown((lo, hi), step, *d)), d.max(0.5)));
        let shy: Vec<Near> = shy.collect();
        let n = (b - a + 1).as_uvec2();
        tried((n.x * n.y) as usize);
        let all: Vec<Option<Spot>> = (0..n.x * n.y)
            .map(|q| {
                let (i, j) = (a.x + (q % n.x) as i32, a.y + (q / n.x) as i32);
                let mut dice = hash(i, j, kind.seed);
                let p =
                    (Vec2::new(i as f32, j as f32) + 0.06 + Vec2::new(next(&mut dice), next(&mut dice)) * 0.88) * step;
                let want = next(&mut dice);
                if want >= kind.share || kind.area.place(p) * kind.mask.place(p) <= 0.0 {
                    return None;
                }
                let mut close = 1.0;
                if let Some(o) = &parents {
                    let (d, [from, to]) = (o.nearest(p), kind.desc.within);
                    if d < from || d > to {
                        return None;
                    }
                    close -= 0.75 * ((d - from) / (to - from).max(0.01)).powf(1.5);
                }
                if shy.iter().zip(&kind.shy).any(|(n, (_, far))| n.nearest(p) < *far) {
                    return None;
                }
                let mut facts = land.quick(p);
                let den = kind.desc.inside.then(|| land.den(p)).flatten().filter(|y| *y < facts.height + 0.3);
                if let Some(floor) = den {
                    (facts.height, facts.slope, facts.light) = (floor, 0.0, facts.light * 0.3);
                }
                let chance = flora.chance(land, k, p, &facts, 1.0) * close;
                if want >= chance {
                    return None;
                }
                let scale = kind.stature(p, third(dice), chance);
                (den.is_some() || flora.free(land, k, p, facts.height, scale)).then_some(Spot {
                    p,
                    dice,
                    rank: hash(i, j, kind.seed ^ 0x77),
                    scale,
                    den,
                })
            })
            .collect();
        let gap = step * kind.close();
        let mut out = vec![];
        for (q, s) in all.iter().enumerate() {
            let Some(s) = s else { continue };
            let (i, j) = ((q as u32 % n.x) as i32, (q as u32 / n.x) as i32);
            if !lies(s, (lo, hi)) {
                continue;
            }
            let beaten = (-1..=1).flat_map(|y| (-1..=1).map(move |x| (i + x, j + y))).any(|(x, y)| {
                let inside = x >= 0 && y >= 0 && x < n.x as i32 && y < n.y as i32 && (x, y) != (i, j);
                inside
                    && all[(y as u32 * n.x) as usize + x as usize]
                        .is_some_and(|o| o.rank > s.rank && o.p.distance_squared(s.p) < gap * gap)
            });
            if !beaten {
                out.push(*s);
            }
        }
        out
    }
}
pub(super) struct Near {
    pub cells: HashMap<(i32, i32), Vec<Vec2>>,
    size: f32,
}
impl Near {
    pub fn new(all: Vec<Spot>, size: f32) -> Self {
        let mut cells: HashMap<_, Vec<Vec2>> = HashMap::new();
        for s in all {
            let c = (s.p / size).floor();
            cells.entry((c.x as i32, c.y as i32)).or_default().push(s.p);
        }
        Self { cells, size }
    }
    pub fn nearest(&self, p: Vec2) -> f32 {
        let c = (p / self.size).floor();
        let mut best = f32::MAX;
        for y in -1..=1 {
            for x in -1..=1 {
                for q in self.cells.get(&(c.x as i32 + x, c.y as i32 + y)).into_iter().flatten() {
                    best = best.min(q.distance_squared(p));
                }
            }
        }
        best.sqrt()
    }
}
