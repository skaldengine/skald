use super::{
    Source,
    bare::{Fill, Run, Vertex},
    place::mix,
};
use crate::Sheet;
use rayon::prelude::*;
use std::{collections::HashMap, sync::Arc};

const ROWS: usize = 32;

#[derive(Clone, Copy)]
struct Look<'a> {
    px: &'a [u8],
    size: [u32; 2],
    bytes: usize,
}
impl Look<'_> {
    fn at<const N: usize>(&self, u: f32, v: f32) -> [f32; N] {
        let [w, h] = self.size;
        let (x, y) = ((u * w as f32 - 0.5).max(0.0), (v * h as f32 - 0.5).max(0.0));
        let (i, j, p, q) = (x as u32, y as u32, x.fract(), y.fract());
        let of = |x: u32, y: u32| (y.min(h - 1) as usize * w as usize + x.min(w - 1) as usize) * self.bytes;
        let all = [(i, j, (1.0 - p) * (1.0 - q)), (i + 1, j, p * (1.0 - q)), (i, j + 1, (1.0 - p) * q)];
        let all = all.into_iter().chain([(i + 1, j + 1, p * q)]);
        all.fold([0.0; N], |s, (x, y, k)| std::array::from_fn(|c| s[c] + self.px[of(x, y) + c] as f32 / 255.0 * k))
    }
}
struct Triangle<'a> {
    at: [[f32; 3]; 3],
    all: [Vertex; 3],
    area: f32,
    fill: Fill,
    look: Option<Look<'a>>,
}
impl<'a> Triangle<'a> {
    fn new(v: &[Vertex], size: [f32; 2], fill: Fill, look: Option<Look<'a>>) -> Option<Self> {
        let mut all = [v[0], v[1], v[2]];
        if all.iter().any(|v| v.pos[3] <= 1e-6) {
            return None;
        }
        let place = |v: &Vertex| {
            let one = 1.0 / v.pos[3];
            [(v.pos[0] * one + 1.0) * 0.5 * size[0], (v.pos[1] * one + 1.0) * 0.5 * size[1], one]
        };
        let mut at = [0, 1, 2].map(|n| place(&all[n]));
        let mut area = side(at[0], at[1], [at[2][0], at[2][1]]);
        if area < 0.0 {
            at.swap(1, 2);
            all.swap(1, 2);
            area = -area;
        }
        (area > 1e-6).then_some(Self { at, all, area, fill, look })
    }
    fn span(&self, n: usize, most: usize) -> std::ops::Range<usize> {
        let of = |f: fn(f32, f32) -> f32| f(f(self.at[0][n], self.at[1][n]), self.at[2][n]);
        let low = of(f32::min).floor().clamp(0.0, most as f32) as usize;
        low..(of(f32::max).ceil().clamp(0.0, most as f32) as usize).max(low)
    }
    fn color(&self, p: [f32; 2]) -> Option<[f32; 4]> {
        let mut share = [0.0; 3];
        for n in 0..3 {
            let (a, b) = (self.at[(n + 1) % 3], self.at[(n + 2) % 3]);
            let d = side(a, b, p);
            let first = a[1] > b[1] || a[1] == b[1] && a[0] < b[0];
            if d < 0.0 || d == 0.0 && !first {
                return None;
            }
            share[n] = d / self.area * self.at[n][2];
        }
        let sum: f32 = share.iter().sum();
        let of = |get: fn(&Vertex) -> [f32; 4]| {
            let [a, b, c] = [0, 1, 2].map(|n| get(&self.all[n]).map(|v| v * share[n] / sum));
            [0, 1, 2, 3].map(|k| a[k] + b[k] + c[k])
        };
        let (color, uv) = (of(|v| v.color), of(|v| v.uv));
        let k = match (self.fill, &self.look) {
            (Fill::Color, _) => [1.0; 4],
            (Fill::Letter, Some(l)) => {
                let t = ((l.at::<1>(uv[0], uv[1])[0] - uv[2] + uv[3]) / (2.0 * uv[3])).clamp(0.0, 1.0);
                [t * t * (3.0 - 2.0 * t); 4]
            }
            (Fill::Picture, Some(l)) => {
                let t = l.at::<4>(uv[0], uv[1]);
                [t[0] * t[3], t[1] * t[3], t[2] * t[3], t[3]]
            }
            _ => return None,
        };
        Some([0, 1, 2, 3].map(|n| color[n] * k[n]))
    }
}
fn side(a: [f32; 3], b: [f32; 3], p: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

pub(super) fn paint(
    px: &mut [u8],
    [w, h]: [u32; 2],
    (vertices, runs): (&[Vertex], &[Run]),
    sheets: &[Arc<Sheet>],
    font: Option<&Sheet>,
) {
    let of = |l: Source| match l {
        Source::Font => font,
        Source::Sheet(n) => n.checked_sub(1).and_then(|n| sheets.get(n as usize)).map(|s| &**s),
    };
    let mut used = HashMap::new();
    for s in runs.iter().filter_map(|r| of(r.from?)) {
        used.entry(s.id).or_insert_with(|| (s, s.lock()));
    }
    let look = |l: Source, n: usize| {
        let (s, inner) = used.get(&of(l)?.id)?;
        (s.bytes as usize >= n).then_some(Look { px: &inner.px, size: s.size, bytes: s.bytes as usize })
    };
    let size = [w as f32, h as f32];
    let triangles = |r: &Run| {
        let look = r.from.and_then(|l| look(l, if r.fill == Fill::Picture { 4 } else { 1 }));
        let mine = &vertices[r.first as usize..(r.first + r.count) as usize];
        mine.chunks_exact(3).filter_map(|v| Triangle::new(v, size, r.fill, look)).collect::<Vec<_>>()
    };
    let all: Vec<Triangle> = runs.iter().flat_map(triangles).collect();
    let row = w as usize * 4;
    px.par_chunks_mut(row * ROWS).enumerate().for_each(|(band, px)| {
        px.fill(0);
        let first = band * ROWS;
        let end = first + px.len() / row;
        for t in &all {
            let (xs, ys) = (t.span(0, w as usize), t.span(1, h as usize));
            for y in ys.start.max(first)..ys.end.min(end) {
                for x in xs.clone() {
                    let Some(c) = t.color([x as f32 + 0.5, y as f32 + 0.5]) else { continue };
                    let o = (y - first) * row + x * 4;
                    let old = [0, 1, 2, 3].map(|n| px[o + n] as f32 / 255.0);
                    let below = mix(old, [0.0; 4], c[3]);
                    (0..4).for_each(|n| px[o + n] = ((c[n] + below[n]).clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
                }
            }
        }
    });
}
