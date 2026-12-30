use crate::mesh::fill::{Fill, Part, corners};
use glam::{Vec3, Vec4};
use std::{
    collections::BTreeMap,
    f32::consts::{PI, TAU},
};

pub(super) const STEPS: [usize; 4] = [1, 2, 4, 8];
pub(super) const SIDES: usize = 3;
const CUTS: usize = 8;
const SLIM: f32 = 10.0;
const TIP: f32 = 0.004;
const AROUND: f32 = 2.598_076_2;
const NEAR: f32 = 4.0;

#[derive(Clone, Copy)]
pub(super) struct Lay {
    pub tris: usize,
    pub bend: f32,
    pub grows: f32,
    pub fits: bool,
    scale: f32,
}

pub(super) struct Rod {
    pub wide: f32,
    pub long: f32,
    pub own: f32,
    pub lays: [Lay; STEPS.len()],
    line: [Vec3; CUTS + 1],
    girth: [f32; CUTS + 1],
    tints: [[u8; 4]; CUTS + 1],
}

impl Rod {
    pub fn of(p: &Part, fill: &Fill) -> Option<Self> {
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
        let tones: Vec<[Vec4; 3]> = p.idx.chunks_exact(3).map(|t| [0, 1, 2].map(|k| tone(t[k], fill))).collect();
        let cuts: [(Vec3, f32, [u8; 4]); CUTS + 1] =
            std::array::from_fn(|k| cut(&tris, &tones, a, way, (k as f32 / CUTS as f32).clamp(TIP, 1.0 - TIP)));
        let (mut line, mut girth, mut tints) = (cuts.map(|c| c.0), cuts.map(|c| c.1), cuts.map(|c| c.2));
        if girth[CUTS - 1] + girth[CUTS] > girth[0] + girth[1] {
            line.reverse();
            girth.reverse();
            tints.reverse();
        }
        let long: f32 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
        let wide = p.size.area / (TAU * long.max(1e-9));
        let off = tris.iter().flatten().map(|q| away(*q, &line)).fold(0.0, f32::max);
        if off > wide * 4.0 {
            return None;
        }
        let places = places(p, fill).len();
        let lays = STEPS.map(|n| {
            let (l, g) = (knots(&line, n), knots(&girth, n));
            let (mut all, mut grows) = (0.0, 0.0);
            for i in 0..n {
                let side = AROUND * l[i].distance(l[i + 1]);
                let (end, both) = if i + 1 == n { (0.0, 1.0) } else { (g[i + 1], 2.0) };
                (all, grows) = (all + side * (g[i] + end), grows + side * both);
            }
            Lay {
                tris: SIDES * (2 * n - 1),
                bend: line.iter().map(|q| away(*q, &l)).fold(off - wide * 2.0, f32::max).max(0.0),
                grows,
                fits: places > SIDES * n && all > 0.0 && grows > 0.0,
                scale: p.size.area / all.max(1e-12),
            }
        });
        Some(Self { wide, long, own: p.size.area, lays, line, girth, tints })
    }

    pub fn holds(&self, other: &Self) -> Option<f32> {
        let ends = [(other.line[0], 0.0), (other.line[CUTS], 0.5)];
        let near = ends.map(|(p, more)| away(p, &self.line) / self.wide + more);
        Some(near[0].min(near[1])).filter(|d| *d < NEAR)
    }
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let (lo, hi) = self.line.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(*p), h.max(*p)));
        (lo - self.wide * NEAR, hi + self.wide * NEAR)
    }
    pub fn ends(&self) -> [Vec3; 2] {
        [self.line[0], self.line[CUTS]]
    }

    pub fn draw(&self, step: usize, more: f32, mut free: BTreeMap<u32, u32>, fill: &Fill) -> Option<Drawn> {
        let (n, lay) = (STEPS[step], self.lays[step]);
        let (line, girth, tints) = (knots(&self.line, n), knots(&self.girth, n), knots(&self.tints, n));
        let axis = (line[n] - line[0]).normalize_or(Vec3::Y);
        let side = axis.any_orthonormal_vector();
        let up = axis.cross(side);
        let mut out = Drawn { idx: vec![], moved: vec![], tints: vec![] };
        let mut put = |c: Vec3, way: Vec3, wide: f32, tint: [u8; 4]| {
            let near = c + way * self.wide;
            let gap = |i: u32| near.distance_squared(fill.verts[i as usize].pos.into());
            let (place, i) = free.iter().map(|(p, i)| (*p, *i)).min_by(|a, b| gap(a.1).total_cmp(&gap(b.1)))?;
            free.remove(&place);
            out.moved.push((i, (c + way * wide).clamp(fill.lo, fill.hi)));
            out.tints.push((i, tint));
            Some(i)
        };
        let mut row = vec![];
        for ((c, g), tint) in line.iter().zip(&girth).zip(&tints).take(n) {
            for a in 0..SIDES {
                let (sin, cos) = (a as f32 * TAU / SIDES as f32).sin_cos();
                row.push(put(*c, side * cos + up * sin, g * lay.scale + more, *tint)?);
            }
        }
        let tip = put(line[n], Vec3::ZERO, 0.0, tints[n])?;
        let rings: Vec<&[u32]> = row.chunks_exact(SIDES).collect();
        for (i, j) in (0..SIDES).map(|i| (i, (i + 1) % SIDES)) {
            for w in rings.windows(2) {
                out.idx.extend([w[0][i], w[0][j], w[1][i], w[0][j], w[1][j], w[1][i]]);
            }
            out.idx.extend([rings[n - 1][i], rings[n - 1][j], tip]);
        }
        Some(out)
    }
}

pub(super) struct Drawn {
    pub idx: Vec<u32>,
    pub moved: Vec<(u32, Vec3)>,
    pub tints: Vec<(u32, [u8; 4])>,
}

pub(super) fn places(p: &Part, fill: &Fill) -> BTreeMap<u32, u32> {
    let mut out = BTreeMap::new();
    for i in &p.idx {
        out.entry(fill.pos_id[*i as usize]).or_insert(*i);
    }
    out
}

fn knots<T: Copy>(line: &[T], n: usize) -> Vec<T> {
    line.iter().copied().step_by(CUTS / n).collect()
}

fn away(p: Vec3, line: &[Vec3]) -> f32 {
    let to = |w: &[Vec3]| {
        let d = w[1] - w[0];
        p.distance(w[0] + d * ((p - w[0]).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0))
    };
    line.windows(2).map(to).fold(f32::MAX, f32::min)
}

fn tone(i: u32, fill: &Fill) -> Vec4 {
    Vec4::from_array(fill.verts[i as usize].color.map(f32::from))
}

fn cut(tris: &[[Vec3; 3]], tones: &[[Vec4; 3]], a: Vec3, way: Vec3, t: f32) -> (Vec3, f32, [u8; 4]) {
    let high = |p: Vec3| (p - a).dot(way) / way.length_squared() - t;
    let (mut sum, mut tint, mut all) = (Vec3::ZERO, Vec4::ZERO, 0.0);
    for (v, c) in tris.iter().zip(tones) {
        let on = |k: usize| {
            let (i, j) = (k, (k + 1) % 3);
            let (from, to) = (high(v[i]), high(v[j]));
            let at = from / (from - to);
            ((from < 0.0) != (to < 0.0)).then(|| (v[i].lerp(v[j], at), c[i].lerp(c[j], at)))
        };
        if let [p, q] = (0..3).filter_map(on).collect::<Vec<_>>()[..] {
            let long = p.0.distance(q.0);
            (sum, tint, all) = (sum + (p.0 + q.0) * 0.5 * long, tint + (p.1 + q.1) * 0.5 * long, all + long);
        }
    }
    let tint = if all > 0.0 { tint / all } else { tones[0][0] };
    let tint = tint.to_array().map(|c| c.round() as u8);
    (if all > 0.0 { sum / all } else { a + way * t }, all / TAU, tint)
}
