//! Die drei Grundformen: Kasten mit runden Kanten, Stange an einem Weg entlang, Drehkörper. Jede ist für sich
//! geschlossen, so dicht unterteilt, dass Beulen und Ausbrüche hineinpassen, und kennt die Richtung ihrer Fasern.
use crate::{cut::Cut, kit::Kit};
use glam::{Affine3A, Quat, Vec3};
use skald_asset::{RawMesh, Vertex, make::st};
use skald_start::models::mesh::{close, grid, vert};
use std::f32::consts::{PI, TAU};

/// Faserrichtung, wie `grain = true` sie in den UV liest: auf ein Achteck gefaltet und um 3 verschoben
fn fibre(n: Vec3) -> [f32; 2] {
    let n = n / n.abs().element_sum().max(1e-6);
    let sign = |x: f32| if x < 0.0 { -1.0 } else { 1.0 };
    let (x, y) = if n.z < 0.0 { ((1.0 - n.y.abs()) * sign(n.x), (1.0 - n.x.abs()) * sign(n.y)) } else { (n.x, n.y) };
    [x + 3.0, y + 3.0]
}
/// Stellen quer über eine Kante der Länge 2h: in den Rundungen dicht, dazwischen gleichmäßig
fn lines(h: f32, r: f32, cell: f32) -> Vec<f32> {
    let (a, n) = (h - r, ((h - r) * 2.0 / cell).ceil().clamp(1.0, 400.0) as usize);
    let mut v = vec![-h, -h + r * 0.35];
    v.extend((0..=n).map(|i| a * (2.0 * i as f32 / n as f32 - 1.0)));
    v.extend([h - r * 0.35, h]);
    v
}
/// 1 am Boden, 0 ab gut zwanzig Zentimetern darüber
fn low(y: f32) -> f32 {
    st(0.22, 0.0, y)
}
/// Weg mit runden Bögen durch die Punkte, `n` Stücke zwischen je zweien
pub fn curve(points: &[(Vec3, f32)], n: usize) -> Vec<(Vec3, f32)> {
    let at = |i: isize| points[i.clamp(0, points.len() as isize - 1) as usize];
    let mut v = vec![];
    for i in 0..points.len() as isize - 1 {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for k in 0..n {
            let t = k as f32 / n as f32;
            let p = b.0 * 2.0
                + (c.0 - a.0) * t
                + (a.0 * 2.0 - b.0 * 5.0 + c.0 * 4.0 - d.0) * t * t
                + (b.0 * 3.0 - a.0 - c.0 * 3.0 + d.0) * t * t * t;
            v.push((p * 0.5, b.1 + (c.1 - b.1) * t));
        }
    }
    v.push(*points.last().unwrap());
    v
}
/// Ecke, von `Cut` geformt und gefärbt
struct Paint {
    c: Cut,
    /// Verschiebt das Rauschen, damit kein Teil dem anderen gleicht
    off: Vec3,
    tone: f32,
    to: Affine3A,
}
impl Paint {
    /// `p`: Stelle vor dem Verschieben, `n`: wohin sie schaut
    fn put(&self, p: Vec3, n: Vec3, edge: f32, bend: impl Fn(Vec3) -> Vec3) -> Vertex {
        let up = self.to.transform_vector3(n).y;
        let s = self.c.skin(p + self.off, up, low(self.to.transform_point3(bend(p)).y), edge, self.tone);
        vert(self.to.transform_point3(bend(p + n * s.lift)), n, s.color)
    }
}
impl Kit {
    fn paint(&mut self, c: Cut, at: Affine3A) -> Paint {
        let off = Vec3::new(self.r(), self.r(), self.r()) * 50.0;
        Paint { c, off, tone: self.r(), to: self.at * at }
    }
    /// Fertiges Stück zum Teil nehmen. `way`: Faserrichtung an einer Stelle
    fn join(&mut self, mut p: RawMesh, way: Option<Vec3>) {
        close(&mut p, 0);
        if let Some(w) = way {
            let uv = fibre(w.normalize_or(Vec3::Y));
            p.vertices.iter_mut().for_each(|v| v.uv = uv);
        }
        self.add(p);
    }
    /// Ohne es zu glätten oder zu drehen
    pub fn add(&mut self, p: RawMesh) {
        let m = &mut self.part().mesh;
        let (from, mats) = (m.vertices.len() as u32, p.materials.iter().map(|n| m.material(n)).collect::<Vec<_>>());
        m.vertices.extend(p.vertices);
        m.indices.extend(p.indices.iter().map(|i| i + from));
        m.tri_material.extend(p.tri_material.iter().map(|i| mats[*i as usize]));
    }
    /// Kasten mit halben Kanten `half` am Platz `at`. `bend` verformt ihn vorher, darf ihn aber nicht umstülpen
    pub fn body(&mut self, mat: &str, half: Vec3, c: Cut, at: Affine3A, bend: impl Fn(Vec3) -> Vec3 + Sync) {
        // Bei sehr kleinen Maßen darf ein Teil dünn werden, aber nicht umstülpen
        let half = half.max(Vec3::splat(0.0015));
        let r = c.round.min(half.min_element() * 0.9);
        let inner = half - r;
        // Ein schmales Teil soll nicht tiefer ausbrechen, als es dick ist
        let c = Cut { rough: c.rough.min(r), chip: c.chip.min(half.min_element() * 0.6), ..c };
        let paint = self.paint(c, at);
        let l = [0, 1, 2].map(|a| lines(half[a], r, c.cell * c.tight[a]));
        let mut m = RawMesh::default();
        for k in 0..6 {
            let (a, s) = (k % 3, if k < 3 { 1.0 } else { -1.0 });
            let (b, d) = ((a + 1) % 3, (a + 2) % 3);
            let (nu, nv) = (l[b].len() - 1, l[d].len() - 1);
            grid(&mut m, mat, nu, nv, false, |u, v| {
                let (i, j) = ((u * nu as f32).round() as usize, (v * nv as f32).round() as usize);
                let mut q = Vec3::ZERO;
                (q[a], q[b], q[d]) = (half[a] * s, l[b][if s > 0.0 { i } else { nu - i }], l[d][j]);
                let base = q.clamp(-inner, inner);
                let n = (q - base).normalize_or(Vec3::Y);
                paint.put(base + n * r, n, st(0.99, 0.85, n.abs().max_element()), &bend)
            });
        }
        let long = (0..3).fold(0, |a, b| if half[b] > half[a] { b } else { a });
        let way = paint.to.transform_vector3(Vec3::AXES[long]);
        self.join(m, c.grain.then_some(way));
    }
    /// Scheibe quer zu z, eine einzige Fläche: so will es Glas mit `thin`
    pub fn pane(&mut self, mat: &str, at: Vec3, x: f32, y: f32) {
        let (to, mut m) = (self.at, RawMesh::default());
        grid(&mut m, mat, 1, 1, false, |u, v| {
            let p = at + Vec3::new((u * 2.0 - 1.0) * x, (v * 2.0 - 1.0) * y, 0.0);
            vert(to.transform_point3(p), to.transform_vector3(Vec3::Z), [1.0, 0.0, 0.5, 0.0])
        });
        self.add(m);
    }
    /// Stange durch die Punkte, jeder mit seinem Halbmesser, an beiden Enden geschlossen
    pub fn rod(&mut self, mat: &str, path: &[(Vec3, f32)], c: Cut) {
        self.shaft(mat, path, c, |_, _| 1.0);
    }
    /// Dasselbe mit eigenem Umriss. `shape`: Winkel und Weg in Metern → Vielfaches des Halbmessers
    pub fn shaft(&mut self, mat: &str, path: &[(Vec3, f32)], c: Cut, shape: impl Fn(f32, f32) -> f32 + Sync) {
        let big = path.iter().map(|p| p.1).fold(0.0, f32::max);
        let c = Cut { rough: c.rough.min(big * 0.25), chip: c.chip.min(big * 0.3), ..c };
        let paint = self.paint(c, Affine3A::IDENTITY);
        // Je Ring: Mitte, Quer, Hoch, Halbmesser, Weg, Kante
        let mut rings: Vec<(Vec3, Vec3, Vec3, f32, f32, f32)> = vec![];
        let (mut side, mut way) = (Vec3::ZERO, 0.0);
        let last = path.len() - 1;
        for i in 0..last {
            let ((a, ra), (b, rb)) = (path[i], path[i + 1]);
            let (long, axis) = (a.distance(b), (b - a).normalize_or(Vec3::Y));
            // Den Querstrich mitnehmen, sonst verdreht sich die Stange
            side = (side - axis * side.dot(axis)).normalize_or(axis.any_orthonormal_vector());
            let up = axis.cross(side);
            let n = (long / c.cell).ceil().clamp(1.0, 90.0) as usize;
            let bev = |r: f32| c.round.max(0.003).min(r * 0.5).min(long * 0.3);
            if i == 0 {
                let e = bev(ra);
                let ends = [(0.0, 0.0, 0.0), (ra - e, 0.0, 0.5), (ra - e * 0.3, e * 0.3, 1.0)];
                rings.extend(ends.map(|(r, y, k)| (a + axis * y, side, up, r, y, k)));
            }
            let (from, to) = (if i == 0 { bev(ra) } else { 0.0 }, if i + 1 == last { long - bev(rb) } else { long });
            for k in (i > 0) as usize..=n {
                let y = from + (to - from) * k as f32 / n as f32;
                rings.push((a + axis * y, side, up, ra + (rb - ra) * y / long.max(1e-6), way + y, 0.0));
            }
            way += long;
            if i + 1 == last {
                let e = bev(rb);
                let ends = [(rb - e * 0.3, e * 0.3, 1.0), (rb - e, 0.0, 0.5), (0.0, 0.0, 0.0)];
                rings.extend(ends.map(|(r, y, k)| (b - axis * y, side, up, r, way - y, k)));
            }
        }
        let (n, nv) = ((big * TAU / c.cell).ceil().clamp(8.0, 40.0) as usize, rings.len() - 1);
        let mut m = RawMesh::default();
        grid(&mut m, mat, n, nv, true, |u, v| {
            let (p, side, up, r, y, edge) = rings[(v * nv as f32).round() as usize];
            let (s, co) = (u * TAU).sin_cos();
            let ray = side * co + up * s;
            if r <= 0.0 {
                return paint.put(p, Vec3::ZERO, 0.0, |p| p);
            }
            paint.put(p + ray * r * shape(u * TAU, y), ray, edge, |p| p)
        });
        let grain = c.grain.then(|| fibre(self.at.transform_vector3(path[last].0 - path[0].0).normalize_or(Vec3::Y)));
        close(&mut m, 0);
        if let Some(whole) = grain {
            let w = m.vertices.len() / (nv + 1);
            for (i, v) in m.vertices.iter_mut().enumerate() {
                // Krumme Äste: jedes Stück hat seine eigene Richtung
                let (_, side, up, ..) = rings[i / w];
                let own = self.at.transform_vector3(side.cross(up));
                v.uv = if path.len() > 2 { fibre(own.normalize_or(Vec3::Y)) } else { whole };
            }
        }
        self.add(m);
    }
    /// Drehkörper um y, `tight.x` teilt ihn ringsum feiner. `line`: Halbmesser und Höhe, der Reihe nach. Beginnt und
    /// endet er nicht auf der Achse, muss er zu seinem Anfang zurückkehren
    pub fn spin(&mut self, mat: &str, line: &[(f32, f32)], c: Cut) {
        self.wheel(mat, line, c, |_, _| 1.0);
    }
    /// Dasselbe mit eigenem Umriss. `shape`: Winkel und Höhe → Vielfaches des Halbmessers
    pub fn wheel(&mut self, mat: &str, line: &[(f32, f32)], c: Cut, shape: impl Fn(f32, f32) -> f32 + Sync) {
        let big = line.iter().map(|p| p.0).fold(0.0, f32::max);
        let paint = self.paint(c, Affine3A::IDENTITY);
        // Halbmesser, Höhe, Kante
        let mut rows = vec![(line[0].0, line[0].1, 1.0)];
        for w in line.windows(2) {
            let ((a, ya), (b, yb)) = (w[0], w[1]);
            let n = ((b - a).hypot(yb - ya) / (c.cell * c.tight.y)).ceil().clamp(1.0, 90.0) as usize;
            rows.extend((1..=n).map(|k| {
                let t = k as f32 / n as f32;
                (a + (b - a) * t, ya + (yb - ya) * t, (k == n) as u32 as f32)
            }));
        }
        let (n, nv) = ((big * TAU / (c.cell * c.tight.x)).ceil().clamp(12.0, 120.0) as usize, rows.len() - 1);
        let mut m = RawMesh::default();
        grid(&mut m, mat, n, nv, true, |u, v| {
            let (r, y, edge) = rows[(v * nv as f32).round() as usize];
            let (s, co) = (u * TAU).sin_cos();
            let ray = if r > 0.0 { Vec3::new(co, 0.0, s) } else { Vec3::ZERO };
            paint.put(ray * r * shape(u * TAU, y) + Vec3::Y * y, ray, edge, |p| p)
        });
        let way = self.at.transform_vector3(Vec3::Y);
        self.join(m, c.grain.then_some(way));
    }
}
/// Dreht die Hochachse in die Richtung `to`
pub fn upright(to: Vec3) -> Quat {
    Quat::from_rotation_arc(Vec3::Y, to.normalize())
}
/// Bogen von `from` bis `to` (Grad) um die Achse z, zum Beispiel für Henkel
pub fn arc(at: Vec3, big: f32, from: f32, to: f32, r: f32, n: usize) -> Vec<(Vec3, f32)> {
    let step = |i: usize| (from + (to - from) * i as f32 / n as f32) / 180.0 * PI;
    (0..=n).map(|i| (at + Vec3::new(step(i).cos(), step(i).sin(), 0.0) * big, r)).collect()
}
