use super::{hierarchy::Surface, parts::pieces};
use glam::Vec3;

const SIDE: f32 = 96.0;
const LEAST: u32 = 4;
const NONE: u32 = u32::MAX;

#[derive(Clone, Copy)]
struct Dot {
    near: f32,
    piece: u32,
}

pub(super) fn hole(from: &[u32], to: &[u32], s: &Surface, deep: f32) -> f32 {
    let at = |i: u32| Vec3::from(s.verts[i as usize].pos);
    let (lo, hi) = from.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), i| (l.min(at(*i)), h.max(at(*i))));
    let dot = (hi - lo).max_element() / SIDE;
    if dot.is_nan() || dot <= 0.0 {
        return 0.0;
    }
    let piece = pieces(from, s.pos_id);
    let widest = |k: usize| {
        let (axis, side) = (k % 3, if k < 3 { 1.0 } else { -1.0 });
        let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
        let size = [u, v].map(|a| ((hi - lo)[a] / dot).ceil() as usize + 1);
        let look = |idx: &[u32]| {
            let spot = |i: u32| {
                let p = (at(i) - lo) / dot;
                Vec3::new(p[u], p[v], p[axis] * side)
            };
            view(idx, spot, |i| piece[&s.pos_id[i as usize]], size)
        };
        torn(&look(from), &look(to), size, deep / dot)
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

fn torn(from: &[Dot], to: &[Dot], [w, h]: [usize; 2], deep: f32) -> u32 {
    let gone = squares(from, w, |k| from[k].near - to[k].near > deep);
    if gone.iter().all(|n| *n < LEAST) {
        return 0;
    }
    let all = squares(from, w, |_| true);
    let mut best = 0;
    for (k, n) in gone.into_iter().enumerate().filter(|(_, n)| *n >= LEAST) {
        let (wide, x, y) = ((n + 2).max((n * 3).div_ceil(2)), k % w, k / w);
        let more = (wide - n) as usize;
        let around = |q: usize| all[q] >= wide && from[q].piece == from[k].piece;
        if n > best && (y..h.min(y + more + 1)).any(|y| (x..w.min(x + more + 1)).any(|x| around(y * w + x))) {
            best = n;
        }
    }
    best
}

fn squares(of: &[Dot], w: usize, here: impl Fn(usize) -> bool) -> Vec<u32> {
    let mut size = vec![0u32; of.len()];
    for k in (0..of.len()).filter(|k| of[*k].piece != NONE && here(*k)) {
        let same = |q: usize| of[q].piece == of[k].piece;
        let inside = k >= w && k % w > 0 && same(k - 1) && same(k - w) && same(k - w - 1);
        size[k] = 1 + if inside { size[k - 1].min(size[k - w]).min(size[k - w - 1]) } else { 0 };
    }
    size
}
