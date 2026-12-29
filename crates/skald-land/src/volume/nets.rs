use super::bricks::{Bricks, CELLS, SIDE, Space};
use glam::{IVec3, Vec3};
use rayon::prelude::*;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
pub struct Shell {
    pub points: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub tris: Vec<[u32; 3]>,
}
impl Shell {
    pub fn part(&self, keep: impl Fn(&[u32; 3]) -> bool) -> Shell {
        let mut to = vec![u32::MAX; self.points.len()];
        let mut out = Shell::default();
        for t in self.tris.iter().filter(|t| keep(t)) {
            let t = t.map(|i| {
                let i = i as usize;
                if to[i] == u32::MAX {
                    to[i] = out.points.len() as u32;
                    out.points.push(self.points[i]);
                    out.normals.push(self.normals[i]);
                }
                to[i]
            });
            out.tris.push(t);
        }
        out
    }
}
struct Quad {
    cells: [usize; 4],
    out: bool,
    at: Vec3,
    normal: Vec3,
}
const EDGES: [(usize, usize); 12] =
    [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)];
const AROUND: [(IVec3, [IVec3; 4]); 3] = [
    (IVec3::X, [IVec3::new(0, 1, 1), IVec3::Z, IVec3::ZERO, IVec3::Y]),
    (IVec3::Y, [IVec3::new(1, 0, 1), IVec3::X, IVec3::ZERO, IVec3::Z]),
    (IVec3::Z, [IVec3::new(1, 1, 0), IVec3::Y, IVec3::ZERO, IVec3::X]),
];
fn corner(c: usize) -> IVec3 {
    IVec3::new((c & 1) as i32, (c >> 1 & 1) as i32, (c >> 2) as i32)
}
fn cell(c: usize) -> IVec3 {
    IVec3::new((c & 3) as i32, (c >> 2 & 3) as i32, (c >> 4) as i32)
}
fn wide(level: usize) -> i32 {
    1 << level
}
fn value(v: &[f32], p: IVec3) -> f32 {
    v[(p.z as usize * SIDE + p.y as usize) * SIDE + p.x as usize]
}

pub(super) fn shell(space: &Space, bricks: &Bricks, fill: impl Fn(IVec3, i32) -> Vec<f32> + Sync) -> (Shell, Vec<f32>) {
    let values: Vec<Vec<f32>> = bricks
        .all
        .par_iter()
        .map(|(l, lo)| {
            let v = fill(*lo, wide(*l));
            if v.iter().all(|x| (*x > 0.0) == (v[0] > 0.0)) { vec![] } else { v }
        })
        .collect();
    let filled = || values.par_iter().zip(&bricks.all).enumerate().filter(|(_, (v, _))| !v.is_empty());
    let made: Vec<(usize, Vec3, Vec3, f32)> = filled()
        .flat_map_iter(|(b, (v, (l, lo)))| (0..CELLS).filter_map(move |c| vertex(space, v, *l, *lo, b, c)))
        .collect();
    let quads: Vec<Quad> = filled().flat_map_iter(|(_, (v, (l, lo)))| quads(space, bricks, v, *l, *lo)).collect();
    let mut id = vec![u32::MAX; bricks.all.len() * CELLS];
    let (mut s, mut sizes) = (Shell::default(), vec![]);
    let mut put = |c: usize, at: Vec3, normal: Vec3, size: f32| {
        id[c] = s.points.len() as u32;
        s.points.push(at);
        s.normals.push(normal);
        sizes.push(size);
    };
    made.into_iter().for_each(|(c, at, normal, size)| put(c, at, normal, size));
    let mut late: BTreeMap<usize, (Vec3, Vec3, f32)> = BTreeMap::new();
    for q in &quads {
        for c in q.cells.iter().filter(|c| id[**c] == u32::MAX) {
            let l = late.entry(*c).or_default();
            *l = (l.0 + q.at, l.1 + q.normal, l.2 + 1.0);
        }
    }
    for (c, (at, normal, n)) in late {
        let size = wide(bricks.all[c / CELLS].0) as f32 * space.step;
        id[c] = s.points.len() as u32;
        s.points.push(at / n);
        s.normals.push(normal.normalize_or(Vec3::Y));
        sizes.push(size);
    }
    for q in quads {
        let q3 = q.cells.map(|c| id[c]);
        for t in [[q3[0], q3[1], q3[2]], [q3[0], q3[2], q3[3]]] {
            if t[0] != t[1] && t[1] != t[2] && t[0] != t[2] {
                s.tris.push(if q.out { t } else { [t[0], t[2], t[1]] });
            }
        }
    }
    (s, sizes)
}
fn vertex(s: &Space, v: &[f32], l: usize, lo: IVec3, b: usize, c: usize) -> Option<(usize, Vec3, Vec3, f32)> {
    let d: [f32; 8] = std::array::from_fn(|k| value(v, cell(c) + corner(k)));
    let inside = d.iter().filter(|d| **d > 0.0).count();
    if inside == 0 || inside == 8 {
        return None;
    }
    let (mut sum, mut n) = (Vec3::ZERO, 0.0);
    for (a, b) in EDGES {
        if (d[a] > 0.0) != (d[b] > 0.0) {
            sum += corner(a).as_vec3().lerp(corner(b).as_vec3(), d[a] / (d[a] - d[b]));
            n += 1.0;
        }
    }
    let g = Vec3::new(
        d[0] - d[1] + d[2] - d[3] + d[4] - d[5] + d[6] - d[7],
        d[0] + d[1] - d[2] - d[3] + d[4] + d[5] - d[6] - d[7],
        d[0] + d[1] + d[2] + d[3] - d[4] - d[5] - d[6] - d[7],
    );
    let size = wide(l) as f32;
    let at = s.origin + ((lo + cell(c) * wide(l)).as_vec3() + sum / n * size) * s.step;
    Some((b * CELLS + c, at, g.normalize_or(Vec3::Y), size * s.step))
}
fn quads(s: &Space, bricks: &Bricks, v: &[f32], l: usize, lo: IVec3) -> Vec<Quad> {
    let mut out = vec![];
    for c in (0..CELLS).map(cell) {
        for (along, around) in AROUND {
            for (k, side) in around.into_iter().enumerate() {
                let (a, b) = (value(v, c + side), value(v, c + side + along));
                if (a > 0.0) == (b > 0.0) {
                    continue;
                }
                let edge = lo + (c + side) * wide(l);
                let [Some(p), Some(q), Some(r), Some(t)] = around.map(|o| bricks.find(edge - o)) else { continue };
                let all = [p, q, r, t];
                let least = all.iter().map(|a| a.0).min();
                if all.iter().position(|a| Some(a.0) == least) != Some(k) {
                    continue;
                }
                let along = along.as_vec3();
                let at = s.at(edge) + along * (a / (a - b) * wide(l) as f32 * s.step);
                let normal = if a > 0.0 { along } else { -along };
                out.push(Quad { cells: all.map(|a| a.1), out: a > 0.0, at, normal });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    fn ball(coarse: usize) -> Shell {
        let mut space = Space::new(Vec3::splat(-8.0), 1.0, coarse + 1);
        space.want(coarse, Vec3::splat(-7.0), Vec3::splat(7.0));
        space.want(0, Vec3::splat(-7.0), Vec3::new(-1.0, 7.0, 7.0));
        let fill = |lo: IVec3, step: i32| {
            let at = |k: usize| IVec3::new((k % SIDE) as i32, (k / SIDE % SIDE) as i32, (k / SIDE / SIDE) as i32);
            (0..SIDE.pow(3)).map(|k| 5.3 - space.at(lo + at(k) * step).length()).collect()
        };
        shell(&space, &space.bricks(), fill).0
    }
    #[test]
    fn a_ball_is_closed_and_faces_out() {
        for coarse in [0, 1, 2] {
            let s = ball(coarse);
            let mut edges: HashMap<(u32, u32), i32> = HashMap::new();
            for t in &s.tris {
                let [a, b, c] = t.map(|i| s.points[i as usize]);
                assert!((b - a).cross(c - a).dot(a + b + c) > -0.01, "{coarse}: {a} {b} {c}");
                assert!(s.normals[t[0] as usize].dot(a) > 0.0);
                for (x, y) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                    *edges.entry((x.min(y), x.max(y))).or_default() += if x < y { 1 } else { -1 };
                }
            }
            assert!(!edges.is_empty() && edges.values().all(|n| *n == 0), "{coarse}: the ball has a hole");
            let off = [0.4, 0.6, 1.6][coarse];
            assert!(s.points.iter().all(|p| (p.length() - 5.3).abs() < off), "{coarse}");
        }
    }
}
