//! Ein Netz an einer Ebene abschneiden und die Wunde schließen. Das Netz muss nicht dicht sein und darf sich selbst
//! durchdringen: Was innen liegt, entscheidet die Umlaufzahl im Querschnitt.
use super::{
    clay::Warp,
    solid::{Corner, Solid, Tri, flat, winding},
};
use glam::{DVec2, DVec3, Vec2, Vec3};
use spade::{ConstrainedDelaunayTriangulation, HasPosition, Point2, Triangulation};
use std::collections::HashMap;

/// Schnitt hinter `n · p = d`, es bleibt die Seite davor
pub(super) struct Plane {
    pub n: DVec3,
    pub d: f64,
    pub face: i32,
}
/// Wo die Schnittfläche Punkte bekommt, damit sie rau werden kann
pub(super) struct Net {
    pub mid: DVec3,
    pub far: f64,
    pub step: f64,
}

#[derive(Clone, Copy)]
struct Dot {
    at: Point2<f64>,
    /// Ecke der alten Oberfläche: Beide Seiten der Kante müssen beim nächsten Schnitt bis aufs letzte Bit gleich
    /// rechnen. Im Innern der Fläche rechnet der Verzug den Punkt zurück
    old: Option<(DVec3, DVec3)>,
}
impl HasPosition for Dot {
    type Scalar = f64;
    fn position(&self) -> Point2<f64> {
        self.at
    }
}

pub(super) fn cut(s: Solid, pl: &Plane, w: &Warp, net: &Net) -> Solid {
    let mut out = Vec::with_capacity(s.len());
    let mut rim: Vec<(Corner, Corner)> = vec![];
    for t in s {
        let h = t.v.map(|c| pl.n.dot(c.p) - pl.d);
        let gone = h.map(|h| h > 0.0);
        match gone.iter().filter(|g| **g).count() {
            0 => out.push(t),
            3 => {}
            n => {
                // Die Ecke, die allein auf ihrer Seite steht, kommt nach vorne
                let r = gone.iter().position(|g| *g == (n == 1)).unwrap();
                let (i, j) = ((r + 1) % 3, (r + 2) % 3);
                let on = |a: usize, b: usize| {
                    let (a, b) = if t.v[a].before(&t.v[b]) { (a, b) } else { (b, a) };
                    Corner::mix(&t.v[a], &t.v[b], (h[a] / (h[a] - h[b])).clamp(0.0, 1.0))
                };
                let (x, y) = (on(r, i), on(r, j));
                let mut put = |a, b, c| out.push(Tri { v: [a, b, c], ..t });
                if n == 1 {
                    put(x, t.v[i], t.v[j]);
                    put(x, t.v[j], y);
                    rim.push((x, y));
                } else {
                    put(t.v[r], x, y);
                    rim.push((y, x));
                }
            }
        }
    }
    if rim.len() > 2 {
        cap(&rim, pl, w, net, &mut out);
    }
    out
}

fn cap(rim: &[(Corner, Corner)], pl: &Plane, w: &Warp, net: &Net, out: &mut Solid) {
    let (ex, ey) = flat(pl.n);
    // Gerastert, damit gleiche Punkte gleich sind. Auch die Umlaufzahl rechnet damit, sonst fielen haarfeine Dreiecke
    // auf die falsche Seite des Randes
    let flat = |p: DVec3| (DVec2::new(p.dot(ex), p.dot(ey)) * 1e8).round() * 1e-8;
    let base = pl.n * pl.d;
    let seg: Vec<(DVec2, DVec2)> = rim.iter().map(|(a, b)| (flat(a.p), flat(b.p))).collect();
    let mut net2 = ConstrainedDelaunayTriangulation::<Dot>::new();
    let mut have = HashMap::new();
    let mut put = |net2: &mut ConstrainedDelaunayTriangulation<Dot>, p: DVec2, old: Option<(DVec3, DVec3)>| {
        let q = (p * 1e8).round();
        *have.entry((q.x as i64, q.y as i64)).or_insert_with(|| {
            let at = Point2::new(q.x * 1e-8, q.y * 1e-8);
            net2.insert(Dot { at, old }).ok()
        })
    };
    let mut lines = vec![];
    for ((a, b), (ca, cb)) in seg.iter().zip(rim) {
        if let (Some(x), Some(y)) = (put(&mut net2, *a, Some((ca.p, ca.o))), put(&mut net2, *b, Some((cb.p, cb.o))))
            && x != y
        {
            lines.push((x, y));
        }
    }
    for (a, b) in lines {
        net2.add_constraint_and_split(a, b, |p| Dot { at: p, old: None });
    }
    // Punkte in der Fläche, leicht versetzt, nicht zu nah am Rand
    let mid = flat(net.mid - pl.n * (net.mid.dot(pl.n) - pl.d));
    let k = (net.far / net.step).ceil() as i32;
    let near = |p: DVec2| {
        seg.iter().any(|(a, b)| {
            let t = ((p - *a).dot(*b - *a) / (*b - *a).length_squared().max(1e-18)).clamp(0.0, 1.0);
            p.distance_squared(*a + (*b - *a) * t) < (net.step * 0.35).powi(2)
        })
    };
    if w.amount > 0.0 {
        for y in -k..=k {
            for x in -k..=k {
                let p = mid + DVec2::new(x as f64 + (y & 1) as f64 * 0.5, y as f64 * 0.866) * net.step;
                if p.distance(mid) < net.far && winding(p, &seg) > 0.5 && !near(p) {
                    put(&mut net2, p, None);
                }
            }
        }
    }
    let n = pl.n.as_vec3();
    let corner = |d: &Dot| {
        let (p, o) = d.old.unwrap_or_else(|| {
            let p = base + ex * d.at.x + ey * d.at.y;
            (p, w.back(p))
        });
        let uv = Vec2::new(o.dot(ex) as f32, o.dot(ey) as f32);
        // Frisch gebrochen: kein Schnee, kein Schmutz, keine Verdeckung
        Corner { p, o, n, uv, c: [255.0, 0.0, 128.0, 0.0] }
    };
    // Zwischen zwei Strecken des Randes ist alles innen oder alles außen. Entschieden wird je Gebiet an seinem größten
    // Dreieck: An den haarfeinen auf einer geraden Schnittkante wäre die Umlaufzahl Zufall
    let mut seen = vec![false; net2.num_all_faces()];
    for f in net2.inner_faces() {
        if std::mem::replace(&mut seen[f.index()], true) {
            continue;
        }
        let (mut todo, mut region) = (vec![f], vec![]);
        while let Some(f) = todo.pop() {
            region.push(f);
            for e in f.adjacent_edges().into_iter().filter(|e| !e.is_constraint_edge()) {
                if let Some(o) = e.rev().face().as_inner()
                    && !std::mem::replace(&mut seen[o.index()], true)
                {
                    todo.push(o);
                }
            }
        }
        let big = region.iter().max_by(|a, b| a.area().total_cmp(&b.area())).unwrap();
        let at = big.vertices().iter().fold(DVec2::ZERO, |s, v| s + DVec2::new(v.data().at.x, v.data().at.y)) / 3.0;
        if winding(at, &seg) > 0.5 {
            let tris = region.iter().map(|f| f.vertices().map(|v| corner(v.data())));
            out.extend(tris.map(|v| Tri { v, mat: 0, face: pl.face }));
        }
    }
}

/// Umlaufzahl im Raum, für einzelne Punkte
pub(super) fn inside(p: Vec3, s: &Solid) -> bool {
    let mut sum = 0.0f64;
    let p = p.as_dvec3();
    for t in s {
        let [a, b, c] = t.v.map(|c| c.o - p);
        let (la, lb, lc) = (a.length(), b.length(), c.length());
        let down = la * lb * lc + a.dot(b) * lc + b.dot(c) * la + c.dot(a) * lb;
        sum += 2.0 * a.dot(b.cross(c)).atan2(down);
    }
    sum > std::f64::consts::TAU
}
