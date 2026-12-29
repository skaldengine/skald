use super::Vertex;
use glam::Vec3;

const SIDE: f32 = 64.0;

pub(super) fn hole(from: &[u32], to: &[u32], verts: &[Vertex], deep: f32) -> f32 {
    let at = |i: u32| Vec3::from(verts[i as usize].pos);
    let (lo, hi) = from.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), i| (l.min(at(*i)), h.max(at(*i))));
    let dot = (hi - lo).max_element() / SIDE;
    if dot.is_nan() || dot <= 0.0 {
        return 0.0;
    }
    let widest = |k: usize| {
        let (axis, side) = (k % 3, if k < 3 { 1.0 } else { -1.0 });
        let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
        let size = [u, v].map(|a| ((hi - lo)[a] / dot).ceil() as usize + 1);
        let spot = |i: u32| {
            let p = (at(i) - lo) / dot;
            Vec3::new(p[u], p[v], p[axis] * side)
        };
        square(&view(from, spot, size), &view(to, spot, size), size[0], deep / dot)
    };
    let n = (0..6).map(widest).max().unwrap_or(0);
    if n > 1 { n as f32 * dot } else { 0.0 }
}

fn view(idx: &[u32], spot: impl Fn(u32) -> Vec3, [w, h]: [usize; 2]) -> Vec<f32> {
    let mut near = vec![f32::MIN; w * h];
    for t in idx.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|k| spot(t[k]));
        let (ab, ac) = (b - a, c - a);
        let turn = ab.x * ac.y - ab.y * ac.x;
        if turn.abs() < 1e-9 {
            continue;
        }
        let (lo, hi) = (a.min(b).min(c), a.max(b).max(c));
        let first = |x: f32| (x - 0.5).ceil().max(0.0) as usize;
        let end = |x: f32, most: usize| ((x - 0.5).floor() + 1.0).max(0.0).min(most as f32) as usize;
        for y in first(lo.y)..end(hi.y, h) {
            for x in first(lo.x)..end(hi.x, w) {
                let (px, py) = (x as f32 + 0.5 - a.x, y as f32 + 0.5 - a.y);
                let (s, t) = ((px * ac.y - py * ac.x) / turn, (ab.x * py - ab.y * px) / turn);
                if s >= 0.0 && t >= 0.0 && s + t <= 1.0 {
                    let z = &mut near[y * w + x];
                    *z = z.max(a.z + s * ab.z + t * ac.z);
                }
            }
        }
    }
    near
}

fn square(from: &[f32], to: &[f32], w: usize, deep: f32) -> u32 {
    let mut size = vec![0u32; from.len()];
    for k in 0..from.len() {
        if from[k] > f32::MIN && from[k] - to[k] > deep {
            let inside = k >= w && k % w > 0;
            size[k] = 1 + if inside { size[k - 1].min(size[k - w]).min(size[k - w - 1]) } else { 0 };
        }
    }
    size.into_iter().max().unwrap_or(0)
}
