//! Drehung jedes Punktes aus seiner Umgebung, damit das feine Netz glatt darauf liegt.
use super::{Cloth, Dq};
use glam::{Mat3, Quat, Vec3};
use skald_asset::weave::Weave;

fn normals(tris: impl Iterator<Item = [u32; 3]>, at: impl Fn(u32) -> Vec3, n: usize) -> Vec<Vec3> {
    let mut out = vec![Vec3::ZERO; n];
    for t in tris {
        let [a, b, c] = t.map(&at);
        let x = (b - a).cross(c - a);
        t.iter().for_each(|k| out[*k as usize] += x);
    }
    out
}
/// Achsen aus Normale und Richtung zum Nachbarn
fn frame(n: Vec3, to: Vec3) -> Quat {
    let n = n.normalize_or(Vec3::Z);
    let x = (to - n * to.dot(n)).normalize_or(n.any_orthonormal_vector());
    Quat::from_mat3(&Mat3::from_cols(x, n.cross(x), n))
}
/// Gleich gerichtete Dreiecke: Beim Zusammenlegen zweier Lagen kommen beide Richtungen vor
pub(super) fn aligned(w: &Weave) -> Vec<[u32; 3]> {
    use std::collections::HashMap;
    let mut by_edge: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
    for (i, t) in w.tris.iter().enumerate() {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            by_edge.entry((a.min(b), a.max(b))).or_default().push(i);
        }
    }
    let mut out = w.tris.clone();
    let mut seen = vec![false; out.len()];
    for s in 0..out.len() {
        let mut todo = vec![s];
        while let Some(i) = todo.pop() {
            if std::mem::replace(&mut seen[i], true) {
                continue;
            }
            let t = out[i];
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                for &j in by_edge[&(a.min(b), a.max(b))].iter().filter(|j| !seen[**j]) {
                    let o = out[j];
                    // Nachbarn laufen die gemeinsame Kante andersherum entlang
                    if (0..3).any(|q| o[q] == a && o[(q + 1) % 3] == b) {
                        out[j].swap(1, 2);
                    }
                    todo.push(j);
                }
            }
        }
    }
    out
}
pub(super) fn rest(w: &Weave, tris: &[[u32; 3]]) -> Vec<(Quat, u32)> {
    let n = w.knots.len();
    let nor = normals(tris.iter().copied(), |k| w.at(k as usize), n);
    let mut next = vec![u32::MAX; n];
    for t in &w.tris {
        for k in 0..3 {
            let (a, b) = (t[k] as usize, t[(k + 1) % 3]);
            next[a] = next[a].min(b);
            next[b as usize] = next[b as usize].min(t[k]);
        }
    }
    (0..n)
        .map(|k| {
            let to = if next[k] == u32::MAX { Vec3::X } else { w.at(next[k] as usize) - w.at(k) };
            (frame(nor[k], to), next[k])
        })
        .collect()
}

impl Cloth {
    /// Lage aller Punkte für die Karte ausschreiben
    pub fn show(&mut self) {
        let n = self.p.len();
        let nor = normals(self.tris.iter().copied(), |k| self.p[k as usize], n);
        self.bones.clear();
        self.bones.extend((0..n).map(|k| {
            let (q0, next) = self.rest[k];
            let to = if next == u32::MAX { Vec3::X } else { self.p[next as usize] - self.p[k] };
            let q = frame(nor[k], to) * q0.inverse();
            bone(q, self.p[k], self.weave.at(k), self.scale)
        }));
    }
}
/// Dreht um den Ruhepunkt `from` und bringt ihn nach `to`
fn bone(q: Quat, to: Vec3, from: Vec3, s: f32) -> Dq {
    let t = to - q * (from * s);
    let d = Quat::from_xyzw(t.x, t.y, t.z, 0.0) * q;
    [q.to_array(), [d.x * 0.5, d.y * 0.5, d.z * 0.5, d.w * 0.5], [s, 0.0, 0.0, 0.0]]
}
