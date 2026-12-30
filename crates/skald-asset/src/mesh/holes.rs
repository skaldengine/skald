use super::{hierarchy::Surface, parts::pieces};
use glam::Vec3;
use rayon::prelude::*;
use std::collections::HashSet;

const SIDE: f32 = 96.0;
const LEAST: u32 = 4;
const AROUND: u8 = 3;
const NONE: u32 = u32::MAX;

#[derive(Clone, Copy)]
struct Dot {
    near: f32,
    piece: u32,
}

pub(super) fn hole(from: &[u32], to: &[u32], s: &Surface, locks: &[bool], deep: f32) -> f32 {
    let at = |i: u32| Vec3::from(s.verts[i as usize].pos);
    let (lo, hi) = from.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), i| (l.min(at(*i)), h.max(at(*i))));
    let dot = (hi - lo).max_element() / SIDE;
    if dot.is_nan() || dot <= 0.0 {
        return 0.0;
    }
    let piece = pieces(from, s.pos_id);
    let of = |i: &u32| piece[&s.pos_id[*i as usize]];
    let left: HashSet<u32> = to.iter().map(of).collect();
    let goes_on: HashSet<u32> = from.iter().filter(|i| locks[**i as usize]).map(of).collect();
    let cut_out = |p: u32| goes_on.contains(&p) && !left.contains(&p);
    let widest = |k: usize| {
        let (axis, side) = (k % 3, if k < 3 { 1.0 } else { -1.0 });
        let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
        let size = [u, v].map(|a| ((hi - lo)[a] / dot).ceil() as usize + 1);
        let look = |idx: &[u32]| {
            let spot = |i: u32| {
                let p = (at(i) - lo) / dot;
                Vec3::new(p[u], p[v], p[axis] * side)
            };
            view(idx, spot, |i| of(&i), size)
        };
        torn(&look(from), &look(to), size, deep / dot, cut_out)
    };
    (0..6).map(widest).max().unwrap_or(0) as f32 * dot
}

fn view(idx: &[u32], spot: impl Fn(u32) -> Vec3, piece: impl Fn(u32) -> u32, [w, h]: [usize; 2]) -> Vec<Dot> {
    let mut out = vec![Dot { near: f32::MIN, piece: NONE }; w * h];
    for t in idx.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|k| spot(t[k]));
        let (ab, ac) = (b - a, c - a);
        let turn = ab.x * ac.y - ab.y * ac.x;
        if turn.abs() < 1e-9 {
            continue;
        }
        let (lo, hi, piece) = (a.min(b).min(c), a.max(b).max(c), piece(t[0]));
        let first = |x: f32| (x - 0.5).ceil().max(0.0) as usize;
        let end = |x: f32, most: usize| ((x - 0.5).floor() + 1.0).max(0.0).min(most as f32) as usize;
        for y in first(lo.y)..end(hi.y, h) {
            for x in first(lo.x)..end(hi.x, w) {
                let (px, py) = (x as f32 + 0.5 - a.x, y as f32 + 0.5 - a.y);
                let (s, t) = ((px * ac.y - py * ac.x) / turn, (ab.x * py - ab.y * px) / turn);
                let near = a.z + s * ab.z + t * ac.z;
                if s >= 0.0 && t >= 0.0 && s + t <= 1.0 && near > out[y * w + x].near {
                    out[y * w + x] = Dot { near, piece };
                }
            }
        }
    }
    out
}

fn torn(from: &[Dot], to: &[Dot], [w, h]: [usize; 2], deep: f32, cut_out: impl Fn(u32) -> bool) -> u32 {
    let gone: Vec<bool> = from.iter().zip(to).map(|(a, b)| a.piece != NONE && a.near - b.near > deep).collect();
    if !gone.contains(&true) {
        return 0;
    }
    let mut sides = vec![0u8; from.len()];
    let mut walk = |line: &mut dyn Iterator<Item = usize>| {
        let mut last = NONE;
        for k in line {
            if !gone[k] {
                last = from[k].piece;
            } else if last == from[k].piece {
                sides[k] += 1;
            }
        }
    };
    for y in 0..h {
        walk(&mut (y * w..(y + 1) * w));
        walk(&mut (y * w..(y + 1) * w).rev());
    }
    for x in 0..w {
        walk(&mut (0..h).map(|y| y * w + x));
        walk(&mut (0..h).rev().map(|y| y * w + x));
    }
    let mut size = vec![0u32; from.len()];
    let counts = |k: &usize| sides[*k] >= AROUND || gone[*k] && cut_out(from[*k].piece);
    for k in (0..from.len()).filter(counts) {
        let inside = k >= w && k % w > 0;
        size[k] = 1 + if inside { size[k - 1].min(size[k - w]).min(size[k - w - 1]) } else { 0 };
    }
    size.into_iter().max().filter(|n| *n >= LEAST).unwrap_or(0)
}

pub(super) fn open_edges(idx: &[u32], pos_id: &[u32]) -> Vec<bool> {
    let mut edges: Vec<[u32; 2]> = idx
        .chunks_exact(3)
        .flat_map(|t| [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]])
        .map(|e| e.map(|i| pos_id[i as usize]))
        .map(|[a, b]| [a.min(b), a.max(b)])
        .collect();
    edges.par_sort_unstable();
    let mut open = vec![false; pos_id.len()];
    for same in edges.chunk_by(|a, b| a == b).filter(|same| same.len() == 1) {
        same[0].iter().for_each(|p| open[*p as usize] = true);
    }
    open
}
