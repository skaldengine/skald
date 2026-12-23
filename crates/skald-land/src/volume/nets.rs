//! Aus einer Funktion im Raum ein Netz: in jedem Würfel, durch den die Oberfläche geht, ein Punkt (Surface Nets).
use glam::Vec3;
use rayon::prelude::*;

#[derive(Clone, Debug, Default)]
pub struct Shell {
    pub points: Vec<Vec3>,
    /// Zeigen in die Luft
    pub normals: Vec<Vec3>,
    pub tris: Vec<[u32; 3]>,
}
impl Shell {
    /// Nur Dreiecke, von denen mindestens eine Ecke bleiben soll, dazu die Punkte, die sie brauchen
    pub fn retain(&mut self, keep: &[bool]) {
        self.tris.retain(|t| t.iter().any(|i| keep[*i as usize]));
        let mut to = vec![u32::MAX; self.points.len()];
        let mut out = Shell::default();
        for t in &self.tris {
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
        *self = out;
    }
}
/// `solid`: positiv im Fels
pub(super) fn shell(
    [nx, ny, nz]: [usize; 3],
    lo: Vec3,
    cell: f32,
    solid: impl Fn(usize, usize, usize) -> f32 + Sync,
) -> Shell {
    let at = |i: usize, j: usize, k: usize| (k * ny + j) * nx + i;
    let v: Vec<f32> = (0..nx * ny * nz).into_par_iter().map(|q| solid(q % nx, q / nx % ny, q / nx / ny)).collect();
    let mut id = vec![u32::MAX; v.len()];
    let mut s = Shell::default();
    let corner = |c: usize| (c & 1, c >> 1 & 1, c >> 2);
    const EDGES: [(usize, usize); 12] =
        [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)];
    for k in 0..nz - 1 {
        for j in 0..ny - 1 {
            for i in 0..nx - 1 {
                let d: [f32; 8] = std::array::from_fn(|c| {
                    let (a, b, e) = corner(c);
                    v[at(i + a, j + b, k + e)]
                });
                let inside = d.iter().filter(|d| **d > 0.0).count();
                if inside == 0 || inside == 8 {
                    continue;
                }
                let (mut sum, mut n) = (Vec3::ZERO, 0.0);
                for (a, b) in EDGES {
                    if (d[a] > 0.0) != (d[b] > 0.0) {
                        let p = |c: usize| Vec3::new((c & 1) as f32, (c >> 1 & 1) as f32, (c >> 2) as f32);
                        sum += p(a).lerp(p(b), d[a] / (d[a] - d[b]));
                        n += 1.0;
                    }
                }
                let g = Vec3::new(
                    d[0] - d[1] + d[2] - d[3] + d[4] - d[5] + d[6] - d[7],
                    d[0] + d[1] - d[2] - d[3] + d[4] + d[5] - d[6] - d[7],
                    d[0] + d[1] + d[2] + d[3] - d[4] - d[5] - d[6] - d[7],
                );
                id[at(i, j, k)] = s.points.len() as u32;
                s.points.push(lo + (Vec3::new(i as f32, j as f32, k as f32) + sum / n) * cell);
                s.normals.push(g.normalize_or(Vec3::Y));
            }
        }
    }
    // Um jede Kante, an der sich Fels und Luft treffen, vier Punkte
    for k in 1..nz - 1 {
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                let a = v[at(i, j, k)] > 0.0;
                let quads = [
                    ((1, 0, 0), [(0, 1, 1), (0, 0, 1), (0, 0, 0), (0, 1, 0)]),
                    ((0, 1, 0), [(1, 0, 1), (1, 0, 0), (0, 0, 0), (0, 0, 1)]),
                    ((0, 0, 1), [(1, 1, 0), (0, 1, 0), (0, 0, 0), (1, 0, 0)]),
                ];
                for ((x, y, z), around) in quads {
                    if a == (v[at(i + x, j + y, k + z)] > 0.0) {
                        continue;
                    }
                    let q = around.map(|(x, y, z)| id[at(i - x, j - y, k - z)]);
                    if q.contains(&u32::MAX) {
                        continue;
                    }
                    let (one, two) = ([q[0], q[1], q[2]], [q[0], q[2], q[3]]);
                    for t in [one, two] {
                        s.tris.push(if a { t } else { [t[0], t[2], t[1]] });
                    }
                }
            }
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_ball_is_closed_and_faces_out() {
        let at = |i: usize, j: usize, k: usize| Vec3::new(i as f32, j as f32, k as f32) - 8.0;
        let s = shell([17, 17, 17], Vec3::splat(-8.0), 1.0, |i, j, k| 5.3 - at(i, j, k).length());
        let mut edges = std::collections::HashMap::new();
        for t in &s.tris {
            let [a, b, c] = t.map(|i| s.points[i as usize]);
            assert!((b - a).cross(c - a).dot(a + b + c) > 0.0);
            assert!(s.normals[t[0] as usize].dot(a) > 0.0);
            for (x, y) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                *edges.entry((x.min(y), x.max(y))).or_insert(0) += 1;
            }
        }
        assert!(edges.values().all(|n| *n == 2));
        assert!(s.points.iter().all(|p| (p.length() - 5.3).abs() < 0.4));
    }
}
