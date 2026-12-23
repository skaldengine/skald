//! Netz in Zellen schneiden, alle Stufen an denselben Ebenen. Dreiecke auf einer Grenze werden zerteilt: Es fehlt
//! nirgends etwas, und nichts ragt in die Nachbarzelle.
use crate::mesh::{Vertex, pack_normal, unpack_normal};
use glam::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct Tri {
    pub v: [u32; 3],
    pub m: u32,
}
/// So viele Dreiecke haben auch ohne gemeinsame Ecken nie mehr als 65.536
const SAFE: usize = 65536 / 3;

pub struct Cells<'a> {
    /// Schnittpunkte kommen hinten dazu
    pub verts: &'a mut Vec<Vertex>,
    /// Näher an der Ebene zählt als darauf
    pub eps: f32,
    pub most: usize,
    /// Je Zelle ihre Dreiecke in jeder Stufe
    pub out: Vec<Vec<Vec<Tri>>>,
}

impl Cells<'_> {
    pub fn split(&mut self, levels: Vec<Vec<Tri>>, depth: u32) {
        // Meist entscheidet die feinste Stufe. Die gröberen können in einer Zelle aber auch mehr Dreiecke haben
        let full = levels.iter().find(|l| l.len() > self.most).filter(|_| depth < 32);
        let plane = full.and_then(|l| self.plane(l));
        let Some((axis, at)) = plane else {
            // Alles auf einem Fleck: Dann eben nach der Reihe, sonst passen die Nummern nicht in 16 Bit
            if levels.iter().any(|l| l.len() > SAFE) {
                let half = |l: &Vec<Tri>| (l[..l.len() / 2].to_vec(), l[l.len() / 2..].to_vec());
                let (a, b) = levels.iter().map(half).unzip();
                self.split(a, depth.max(32));
                return self.split(b, depth.max(32));
            }
            if levels.iter().any(|l| !l.is_empty()) {
                self.out.push(levels);
            }
            return;
        };
        let (mut a, mut b) = (vec![], vec![]);
        let mut cuts = std::collections::HashMap::new();
        for l in levels {
            let (mut x, mut y) = (vec![], vec![]);
            for t in l {
                self.cut(t, axis, at, &mut cuts, &mut x, &mut y);
            }
            a.push(x);
            b.push(y);
        }
        self.split(a, depth + 1);
        self.split(b, depth + 1);
    }
    /// Quer zur längsten Seite durch die Mitte der Dreiecke
    fn plane(&self, tris: &[Tri]) -> Option<(usize, f32)> {
        let mid = |t: &Tri| t.v.map(|i| Vec3::from(self.verts[i as usize].pos)).iter().sum::<Vec3>() / 3.0;
        let (lo, hi) = tris.iter().map(mid).fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(p), h.max(p)));
        let d = hi - lo;
        let axis = (0..3).max_by(|a, b| d[*a].total_cmp(&d[*b]))?;
        if d[axis] <= self.eps * 8.0 {
            return None;
        }
        let mut c: Vec<f32> = tris.iter().map(|t| mid(t)[axis]).collect();
        let k = c.len() / 2;
        Some((axis, *c.select_nth_unstable_by(k, f32::total_cmp).1))
    }

    fn cut(
        &mut self,
        t: Tri,
        axis: usize,
        at: f32,
        cuts: &mut std::collections::HashMap<(u32, u32), u32>,
        low: &mut Vec<Tri>,
        high: &mut Vec<Tri>,
    ) {
        let d = t.v.map(|i| {
            let d = self.verts[i as usize].pos[axis] - at;
            if d.abs() < self.eps { 0.0 } else { d }
        });
        if d.iter().all(|d| *d <= 0.0) {
            return low.push(t);
        }
        if d.iter().all(|d| *d >= 0.0) {
            return high.push(t);
        }
        let (mut a, mut b) = (vec![], vec![]);
        for k in 0..3 {
            let (i, j, x, y) = (t.v[k], t.v[(k + 1) % 3], d[k], d[(k + 1) % 3]);
            if x <= 0.0 {
                a.push(i);
            }
            if x >= 0.0 {
                b.push(i);
            }
            if x * y < 0.0 {
                // Beide Nachbarn an dieser Kante bekommen dieselbe Ecke
                let key = (i.min(j), i.max(j));
                let n = *cuts.entry(key).or_insert_with(|| {
                    let (p, q) = (self.verts[key.0 as usize], self.verts[key.1 as usize]);
                    let s = (at - p.pos[axis]) / (q.pos[axis] - p.pos[axis]);
                    self.verts.push(between(&p, &q, s));
                    self.verts.len() as u32 - 1
                });
                a.push(n);
                b.push(n);
            }
        }
        for (poly, out) in [(a, low), (b, high)] {
            for k in 1..poly.len().saturating_sub(1) {
                out.push(Tri { v: [poly[0], poly[k], poly[k + 1]], m: t.m });
            }
        }
    }
}

fn between(a: &Vertex, b: &Vertex, s: f32) -> Vertex {
    let n = unpack_normal(a.normal).lerp(unpack_normal(b.normal), s);
    Vertex {
        pos: Vec3::from(a.pos).lerp(b.pos.into(), s).into(),
        normal: pack_normal(n.normalize_or(Vec3::Y)),
        tangent: a.tangent,
        uv: std::array::from_fn(|k| a.uv[k] + (b.uv[k] - a.uv[k]) * s),
        color: std::array::from_fn(|k| (a.color[k] as f32 + (b.color[k] as f32 - a.color[k] as f32) * s).round() as u8),
    }
}
