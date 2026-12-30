use crate::mesh::Vertex;
use glam::{Vec2, Vec3};

const STEEP: f32 = 0.2;

#[derive(Clone, Copy)]
pub(super) struct Piece {
    pub at: [Vec2; 3],
    pub uv: [Vec2; 3],
}
impl Piece {
    pub fn area(&self) -> f32 {
        half_cross(self.at).abs()
    }
    pub fn print(&self) -> f32 {
        half_cross(self.uv)
    }
}

pub(super) struct Sheet {
    pub mid: Vec3,
    pub long: Vec3,
    pub wide: Vec3,
    pub half: Vec2,
    pub depth: f32,
    pub area: f32,
    pub lift: Vec2,
    pub pieces: Vec<Piece>,
    pub corners: Vec<(u32, Vec2)>,
}

impl Sheet {
    pub fn of(part: &[u32], verts: &[Vertex]) -> Option<Self> {
        let pos = |i: u32| Vec3::from(verts[i as usize].pos);
        let uv = |t: [u32; 3]| t.map(|i| Vec2::from(verts[i as usize].uv));
        let tris = once(part, verts);
        let faces: Vec<Vec3> = tris.iter().map(|t| face(t.map(pos))).collect();
        let area: f32 = faces.iter().map(|f| f.length()).sum();
        if area.is_nan() || area <= 1e-12 {
            return None;
        }
        let (o, up) = (pos(tris[0][0]), facing(&faces, tris.iter().map(|t| half_cross(uv(*t))), area)?);
        let x = up.any_orthonormal_vector();
        let y = up.cross(x);
        let points: Vec<Vec2> = tris.as_flattened().iter().map(|i| on(pos(*i) - o, x, y)).collect();
        let (turn, lo, hi) = smallest(&points, area)?;
        let (long, wide) = (x * turn.x + y * turn.y, y * turn.x - x * turn.y);
        let (half, mid) = ((hi - lo) * 0.5, (hi + lo) * 0.5);
        if half.y < half.x * 1e-4 {
            return None;
        }
        let place = |i: u32| (on(pos(i) - o, long, wide) - mid) / half;
        let (mut low, mut high, mut deep, mut lift) = (f32::MAX, f32::MIN, 0.0, Vec2::ZERO);
        for (t, f) in tris.iter().zip(&faces) {
            let d = t.map(|i| (pos(i) - o).dot(up));
            (low, high) = (d.into_iter().fold(low, f32::min), d.into_iter().fold(high, f32::max));
            deep += d.iter().sum::<f32>() / 3.0 * f.length() / area;
            let stands = f.dot(up).abs().max(f.length() * STEEP).max(1e-20);
            let slope = on(*f, long, wide) / stands;
            lift += (slope * slope + 1.0).map(f32::sqrt) * f.length() / area;
        }
        Some(Self {
            mid: o + long * mid.x + wide * mid.y + up * deep,
            long,
            wide,
            half,
            depth: high - low,
            area,
            lift,
            pieces: tris.iter().map(|t| Piece { at: t.map(place), uv: uv(*t) }).collect(),
            corners: tris.as_flattened().iter().map(|i| (*i, place(*i))).collect(),
        })
    }
}

pub(super) fn bounds(points: impl Iterator<Item = Vec2>) -> (Vec2, Vec2) {
    points.fold((Vec2::MAX, Vec2::MIN), |(l, h), p| (l.min(p), h.max(p)))
}

pub(super) fn trimmed(pieces: &[Piece], size: Vec2) -> (Vec2, Vec2) {
    let (lo, hi) = bounds(pieces.iter().flat_map(|p| p.at));
    let (half, all) = ((hi - lo) * 0.5, pieces.iter().map(Piece::area).sum::<f32>());
    let fill = all / (half.x * half.y * 4.0).max(1e-12);
    if fill > 0.98 {
        return ((lo + hi) * 0.5, half);
    }
    let mean = pieces.iter().map(|p| (p.at[0] + p.at[1] + p.at[2]) * (p.area() / 3.0)).sum::<Vec2>() / all.max(1e-12);
    let real = half * size;
    let even = real.min_element() / real.max_element().max(1e-12) * 0.5;
    let less = if real.x >= real.y { Vec2::new(even, 1.0 - even) } else { Vec2::new(1.0 - even, even) };
    let half = half * Vec2::new(fill.powf(less.x), fill.powf(less.y));
    (mean.clamp(lo + half, hi - half), half)
}

fn half_cross(t: [Vec2; 3]) -> f32 {
    (t[1] - t[0]).perp_dot(t[2] - t[0]) * 0.5
}
fn face(t: [Vec3; 3]) -> Vec3 {
    (t[1] - t[0]).cross(t[2] - t[0]) * 0.5
}
fn on(d: Vec3, x: Vec3, y: Vec3) -> Vec2 {
    Vec2::new(d.dot(x), d.dot(y))
}

fn once(part: &[u32], verts: &[Vertex]) -> Vec<[u32; 3]> {
    let (mut seen, mut out) = (vec![], vec![]);
    for t in part.chunks_exact(3) {
        let mut key = [0, 1, 2].map(|k| verts[t[k] as usize].pos.map(f32::to_bits));
        key.sort_unstable();
        if !seen.contains(&key) {
            seen.push(key);
            out.push([t[0], t[1], t[2]]);
        }
    }
    out
}

fn facing(faces: &[Vec3], prints: impl Iterator<Item = f32>, area: f32) -> Option<Vec3> {
    let plain: Vec3 = faces.iter().sum();
    let turned: Vec3 = faces.iter().zip(prints).map(|(f, p)| if p < 0.0 { -*f } else { *f }).sum();
    let best = if turned.length() > plain.length() * 1.01 { turned } else { plain };
    if best.length() > area * STEEP {
        return best.try_normalize();
    }
    faces.iter().max_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))?.try_normalize()
}

fn smallest(points: &[Vec2], area: f32) -> Option<(Vec2, Vec2, Vec2)> {
    let along = |u: Vec2| bounds(points.iter().map(|p| Vec2::new(p.dot(u), p.dot(u.perp()))));
    let (mut best, mut least) = (None, f32::MAX);
    for t in points.chunks_exact(3) {
        for d in [t[1] - t[0], t[2] - t[1], t[0] - t[2]] {
            if d.length_squared() < area * 1e-6 {
                continue;
            }
            let u = d.normalize();
            let (lo, hi) = along(u);
            let size = (hi - lo).element_product();
            if size < least * 0.999 {
                (best, least) = (Some((u, lo, hi)), size);
            }
        }
    }
    let (u, lo, hi) = best?;
    if (hi - lo).x >= (hi - lo).y {
        return Some((u, lo, hi));
    }
    let (lo, hi) = along(u.perp());
    Some((u.perp(), lo, hi))
}
