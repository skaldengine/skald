use super::{
    MAX_T, MAX_V,
    facing::packed,
    fill::{Fill, Part, corners},
    foliage::by_place,
    hierarchy::{Coarse, split},
};
use glam::Vec3;
use meshopt::VertexDataAdapter;
use rayon::prelude::*;
use std::{
    collections::BTreeMap,
    f32::consts::{PI, TAU},
};

const MANY: usize = 24;
const SLIM: f32 = 10.0;
const TIP: f32 = 0.004;
const LEFT: f32 = 0.85;
const HALF: f32 = 0.5;
const CUTS: usize = 8;
const STEPS: [usize; 4] = [1, 2, 4, 8];
const SIDES: usize = 3;
const AROUND: f32 = 5.196_152_4;

pub(super) struct Rods<'a> {
    fill: &'a Fill<'a>,
    vd: &'a VertexDataAdapter<'a>,
    all: Vec<Option<Rod>>,
    mids: Vec<Vec3>,
    stands: Vec<f32>,
    stood: Vec<bool>,
}

struct Rod {
    line: [Vec3; CUTS + 1],
    long: [f32; STEPS.len()],
    bend: [f32; STEPS.len()],
    wide: f32,
    places: usize,
}

struct Choice {
    err: f32,
    tris: usize,
    step: usize,
    kept: Vec<(u32, f32)>,
}

impl Rod {
    fn of(p: &Part, fill: &Fill) -> Option<Self> {
        let far = |o: Vec3| {
            let all = p.idx.iter().map(|i| Vec3::from(fill.verts[*i as usize].pos));
            all.max_by(|a, b| a.distance_squared(o).total_cmp(&b.distance_squared(o)))
        };
        let a = far(p.mid)?;
        let way = far(a)? - a;
        if way.length_squared() < p.size.area / PI * SLIM {
            return None;
        }
        let tris: Vec<[Vec3; 3]> = corners(&p.idx, fill.verts).collect();
        let line: [Vec3; CUTS + 1] =
            std::array::from_fn(|k| middle(&tris, a, way, (k as f32 / CUTS as f32).clamp(TIP, 1.0 - TIP)));
        let long = STEPS.map(|n| knots(&line, n).windows(2).map(|w| w[0].distance(w[1])).sum::<f32>());
        let wide = p.size.area / (PI * long[STEPS.len() - 1].max(1e-9));
        let off = tris.iter().flatten().map(|q| away(*q, &line)).fold(0.0, f32::max);
        let bend = STEPS.map(|n| {
            let knots = knots(&line, n);
            line.iter().map(|q| away(*q, &knots)).fold(off - wide, f32::max).max(0.0)
        });
        let places = places(p, fill).len();
        (off < wide * 2.0).then_some(Self { line, long, bend, wide, places })
    }
    fn fits(&self, n: usize) -> bool {
        self.places >= SIDES * (n + 1)
    }
}

impl<'a> Rods<'a> {
    pub fn new(fill: &'a Fill<'a>, vd: &'a VertexDataAdapter<'a>, on: bool) -> Self {
        let mut all: Vec<Option<Rod>> =
            if on { fill.parts.par_iter().map(|p| Rod::of(p, fill)).collect() } else { vec![] };
        if all.iter().flatten().count() < MANY {
            all.clear();
        }
        let mids = fill.parts.iter().map(|p| p.mid).collect();
        let stands = fill.parts.iter().map(|p| p.size.area).collect();
        Self { fill, vd, all, mids, stands, stood: vec![false; fill.parts.len()] }
    }

    pub fn stand(&mut self, new: &[(u32, f32)]) {
        for (k, area) in new {
            (self.stands[*k as usize], self.stood[*k as usize]) = (*area, *area > 0.0);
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
                *sum = (sum.0 + self.left([t].into_iter(), &[]), sum.1 + 1);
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
        let thin = |k: u32| self.rod(k).is_some_and(|r| r.wide * 0.5 <= floor);
        here.retain(|k, n| thin(*k) && all[*k as usize] == *n);
        if here.is_empty() {
            return None;
        }
        let mine = |t: &[u32]| here.contains_key(&self.fill.part(t));
        let to: Vec<u32> = made.map_or_else(|| from.to_vec(), Coarse::idx);
        let mut moved = made.map_or_else(Vec::new, |c| c.moved.clone());
        let want: f32 = here.keys().map(|k| self.stands[*k as usize]).sum();
        if made.is_some() && self.left(to.chunks_exact(3).filter(|t| mine(t)), &moved) > want * LEFT {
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
        let n = STEPS[best.step];
        let mut parts = if rest.is_empty() { vec![] } else { split(&rest, self.vd) };
        for some in best.kept.chunks(MAX_V / (SIDES * (n + 1))) {
            let mut idx = vec![];
            for (k, area) in some {
                self.draw(*k, best.step, *area, &mut idx, &mut moved)?;
            }
            parts.extend(packed(&idx));
        }
        let stands = here.keys().map(|k| (*k, 0.0)).chain(best.kept).collect();
        Some(Coarse { parts, sphere: own.0, err: best.err * 1.0001 + 1e-7, moved, stands })
    }

    fn left<'b>(&self, tris: impl Iterator<Item = &'b [u32]>, moved: &[(u32, Vec3)]) -> f32 {
        let now: BTreeMap<u32, Vec3> = moved.iter().copied().collect();
        let at = |i: u32| now.get(&i).copied().unwrap_or(self.fill.verts[i as usize].pos.into());
        tris.map(|t| (at(t[1]) - at(t[0])).cross(at(t[2]) - at(t[0])).length() * 0.5).sum()
    }

    fn best(&self, order: &[u32], budget: usize, floor: f32) -> Option<Choice> {
        let mut best: Option<Choice> = None;
        for (step, n) in STEPS.iter().enumerate() {
            let one = SIDES * 2 * n;
            for count in 1..=order.len().min(budget / one) {
                let Some((kept, err)) = self.choice(order, count, step) else { continue };
                let (err, tris) = (err.max(floor), count * one);
                if best.as_ref().is_none_or(|b| (err, tris) < (b.err, b.tris)) {
                    best = Some(Choice { err, tris, step, kept });
                }
            }
        }
        best
    }

    fn choice(&self, order: &[u32], count: usize, step: usize) -> Option<(Vec<(u32, f32)>, f32)> {
        let (mut kept, mut err) = (vec![], 0.0f32);
        for g in 0..count {
            let some = &order[g * order.len() / count..(g + 1) * order.len() / count];
            let long = |k: &u32| self.rod(*k).filter(|r| r.fits(STEPS[step])).map(|r| (r.long[step], *k));
            let (long, k) = some.iter().filter_map(long).max_by(|a, b| a.0.total_cmp(&b.0))?;
            let area: f32 = some.iter().map(|k| self.stands[*k as usize]).sum();
            err = err.max(area / (AROUND * long)).max(self.rod(k)?.bend[step]);
            kept.push((k, area));
        }
        Some((kept, err))
    }

    fn draw(&self, k: u32, step: usize, area: f32, idx: &mut Vec<u32>, moved: &mut Vec<(u32, Vec3)>) -> Option<()> {
        let (rod, n) = (self.rod(k)?, STEPS[step]);
        let knots = knots(&rod.line, n);
        let axis = (knots[n] - knots[0]).normalize_or(Vec3::Y);
        let side = axis.any_orthonormal_vector();
        let up = axis.cross(side);
        let mut free = places(&self.fill.parts[k as usize], self.fill);
        let mut row = vec![];
        for (c, a) in knots.iter().flat_map(|c| (0..SIDES).map(move |a| (*c, a))) {
            let (sin, cos) = (a as f32 * TAU / SIDES as f32).sin_cos();
            let way = side * cos + up * sin;
            let near = c + way * rod.wide * 0.5;
            let gap = |i: u32| near.distance_squared(self.fill.verts[i as usize].pos.into());
            let (place, i) = free.iter().map(|(p, i)| (*p, *i)).min_by(|a, b| gap(a.1).total_cmp(&gap(b.1)))?;
            free.remove(&place);
            row.push(i);
            let to = c + way * (area / (AROUND * rod.long[step]));
            moved.push((i, to.clamp(self.fill.lo, self.fill.hi)));
        }
        for (a, b) in row.chunks_exact(SIDES).zip(row.chunks_exact(SIDES).skip(1)) {
            for (i, j) in (0..SIDES).map(|i| (i, (i + 1) % SIDES)) {
                idx.extend([a[i], a[j], b[i], a[j], b[j], b[i]]);
            }
        }
        Some(())
    }
}

fn places(p: &Part, fill: &Fill) -> BTreeMap<u32, u32> {
    let mut out = BTreeMap::new();
    for i in &p.idx {
        out.entry(fill.pos_id[*i as usize]).or_insert(*i);
    }
    out
}

fn knots(line: &[Vec3], n: usize) -> Vec<Vec3> {
    line.iter().copied().step_by(CUTS / n).collect()
}

fn away(p: Vec3, line: &[Vec3]) -> f32 {
    let to = |w: &[Vec3]| {
        let d = w[1] - w[0];
        p.distance(w[0] + d * ((p - w[0]).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0))
    };
    line.windows(2).map(to).fold(f32::MAX, f32::min)
}

fn middle(tris: &[[Vec3; 3]], a: Vec3, way: Vec3, t: f32) -> Vec3 {
    let high = |p: Vec3| (p - a).dot(way) / way.length_squared() - t;
    let (mut sum, mut all) = (Vec3::ZERO, 0.0);
    for v in tris {
        let cut = |k: usize| {
            let (p, q) = (v[k], v[(k + 1) % 3]);
            let (from, to) = (high(p), high(q));
            ((from < 0.0) != (to < 0.0)).then(|| p.lerp(q, from / (from - to)))
        };
        if let [p, q] = (0..3).filter_map(cut).collect::<Vec<_>>()[..] {
            let long = p.distance(q);
            (sum, all) = (sum + (p + q) * 0.5 * long, all + long);
        }
    }
    if all > 0.0 { sum / all } else { a + way * t }
}
