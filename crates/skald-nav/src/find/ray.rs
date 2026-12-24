//! Gerade über das Netz laufen: Wie weit kommt man, und wo rutscht man an einer Wand entlang?
use crate::{
    flat,
    mesh::{Mesh, NONE, Ref, Spot},
    side,
};
use glam::Vec3;

/// Ergebnis einer geraden Linie
#[derive(Clone, Copy, Debug)]
pub struct Wall {
    /// So weit kam sie
    pub at: Spot,
    /// Kante, an der sie endete, `None` = frei bis ans Ziel
    pub wall: Option<(Vec3, Vec3)>,
}
impl Mesh {
    pub fn ray(&self, from: Spot, to: Vec3) -> Wall {
        self.ray_over(from, to, |_| true)
    }
    /// Dasselbe, nur über Vielecke, die `pass` erlaubt: Vor einer abgeschlossenen Tür ist dann Schluss wie vor einer Wand
    pub fn ray_over(&self, from: Spot, to: Vec3, pass: impl Fn(Ref) -> bool) -> Wall {
        let mut s = from;
        let mut last = NONE;
        for _ in 0..256 {
            let Some((t, p)) = self.get(s.poly) else { return Wall { at: s, wall: None } };
            let d = flat(to - s.at);
            // Wo verlässt die Linie dieses Vieleck?
            let mut out = (1.0f32, usize::MAX);
            for k in 0..p.n as usize {
                let (a, b) = t.edge(p, k);
                let e = flat(b - a);
                let slope = e.x * d.z - e.z * d.x;
                // Fast gleichlaufende Kanten zählen nicht, sonst endet eine Linie an der Wand, neben der sie herläuft
                if slope < -1e-9 && slope * slope > 1e-7 * e.length_squared() * d.length_squared() {
                    let u = (side(a, b, s.at) / -slope).max(0.0);
                    if u < out.0 {
                        out = (u, k);
                    }
                }
            }
            let at = s.at.lerp(to, out.0);
            if out.1 == usize::MAX {
                let end = Spot { at: to, poly: s.poly };
                return Wall { at: Spot { at: Vec3::new(to.x, self.height(end), to.z), ..end }, wall: None };
            }
            let mut next = NONE;
            self.exits(s.poly, |n, k, a, b| {
                let e = flat(b - a);
                let w = flat(at - a).dot(e) / e.length_squared().max(1e-9);
                if k == out.1 && n != last && (-1e-3..=1.0 + 1e-3).contains(&w) {
                    next = n;
                }
            });
            if next == NONE {
                next = self.round(s.poly, at, d.normalize_or_zero());
            }
            if next == NONE || !pass(next) {
                let y = self.height(Spot { at, poly: s.poly });
                let at = Spot { at: Vec3::new(at.x, y, at.z), poly: s.poly };
                return Wall { at, wall: Some(t.edge(p, out.1)) };
            }
            last = s.poly;
            s = Spot { at, poly: next };
        }
        Wall { at: s, wall: None }
    }
    /// Die Linie trifft genau eine Ecke: Liegt dort ein anderes Vieleck, in dem es in Richtung `d` weitergeht?
    fn round(&self, poly: Ref, at: Vec3, d: Vec3) -> Ref {
        let ahead = at + d * 0.004;
        let mut seen = vec![poly];
        let mut k = 0;
        while let Some(&r) = seen.get(k).filter(|_| k < 12) {
            k += 1;
            if r != poly && self.get(r).is_some_and(|(t, p)| t.depth(p, ahead) > -1e-4) {
                return r;
            }
            self.exits(r, |n, _, a, b| {
                if !seen.contains(&n) && flat(crate::onto(a, b, at).0 - at).length() < 2e-3 {
                    seen.push(n);
                }
            });
        }
        NONE
    }
    /// Nach `to` gehen und an Wänden entlangrutschen
    pub fn slide(&self, from: Spot, to: Vec3) -> Spot {
        let (mut s, mut to) = (from, to);
        for _ in 0..4 {
            let r = self.ray(s, to);
            s = r.at;
            let Some((a, b)) = r.wall else { break };
            let e = flat(b - a).normalize_or_zero();
            let rest = flat(to - s.at);
            let along = e * rest.dot(e);
            if along.length_squared() < 1e-8 {
                break;
            }
            // Ein Hauch nach innen, sonst bleibt die nächste Linie an derselben Kante hängen
            to = s.at + along + Vec3::new(-e.z, 0.0, e.x) * 2e-4;
        }
        s
    }
}
