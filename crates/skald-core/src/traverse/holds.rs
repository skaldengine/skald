//! Griffe und Tritte im Fels: Rund um den Ort, an den ein Glied will, werden Strahlen in die Wand geschickt, und der
//! beste Vorsprung gewinnt. Nichts davon steht in der Szene, es zählt nur das Netz.
use super::{ctx::Ctx, way::sole_grip};
use crate::anim::Grip;
use glam::Vec3;

/// Ebene, in der geklettert wird
#[derive(Clone, Copy, Debug)]
pub struct Plane {
    pub p: Vec3,
    pub n: Vec3,
}
impl Plane {
    pub fn right(&self) -> Vec3 {
        Vec3::Y.cross(self.n).normalize_or(Vec3::X)
    }
    pub fn up(&self) -> Vec3 {
        self.n.cross(self.right())
    }
}
/// Zwei Ringe um die Mitte
const RINGS: [(f32, usize); 3] = [(0.0, 1), (0.09, 6), (0.18, 10)];

impl Ctx<'_> {
    /// Darf hier frei geklettert werden?
    pub fn rough(&self, id: u32, soil: bool) -> bool {
        self.climb(id).unwrap_or(id == 0 && soil)
    }
    /// Die Wand um `at` herum im Großen: fünf bis neun Strahlen, daraus eine Ebene. `n`: bisherige Normale
    pub fn plane(&self, at: Vec3, n: Vec3, soil: bool) -> Option<Plane> {
        let old = Plane { p: at, n };
        let (r, u, s) = (old.right(), old.up(), self.s);
        let hit = |x: f32, y: f32| {
            let from = at + (r * x + u * y + n * 0.7) * s;
            self.feel.ray(from, -n, 1.5 * s).filter(|h| self.rough(h.entity, soil)).map(|h| (h.pos, h.normal))
        };
        let mid = hit(0.0, 0.0).or_else(|| hit(0.0, 0.15)).or_else(|| hit(0.0, -0.15))?;
        let (mut p, mut m, mut k) = (mid.0, mid.1, 1.0);
        for (x, y) in [(-0.3, 0.0), (0.3, 0.0), (0.0, 0.45), (0.0, -0.45), (-0.25, -0.8), (0.25, -0.8), (0.0, 0.7)] {
            if let Some((q, w)) = hit(x, y)
                && (q - mid.0).dot(n).abs() < 0.7 * s
            {
                (p, m, k) = (p + q - (r * x + u * y) * s, m + w, k + 1.0);
            }
        }
        let n = (m / k).normalize_or(n);
        Some(Plane { p: p / k, n })
    }
    /// Ist hier noch Fels? Meist genügt ein Strahl. Er kann zerbrechen oder verschwinden, während jemand an ihm hängt
    pub fn rocky(&self, pl: &Plane, soil: bool) -> bool {
        let (r, u, s) = (pl.right(), pl.up(), self.s);
        let spots = [(0.0, 0.0), (0.0, 0.15), (0.0, -0.15), (-0.3, 0.0), (0.3, 0.0), (0.0, 0.45), (0.0, -0.45)];
        spots.into_iter().any(|(x, y)| {
            let from = pl.p + (r * x + u * y + pl.n * 0.7) * s;
            self.feel.ray(from, -pl.n, 1.5 * s).is_some_and(|h| self.rough(h.entity, soil))
        })
    }
    /// Bester Griff (`hand`) oder Tritt um `want`
    pub fn hold(&self, want: Vec3, pl: &Plane, hand: bool, soil: bool) -> Option<(Grip, u32)> {
        let (r, u, s) = (pl.right(), pl.up(), self.s);
        let mut best: Option<(f32, crate::phys::Hit)> = None;
        for (radius, n) in RINGS {
            for k in 0..n {
                let a = std::f32::consts::TAU * k as f32 / n as f32;
                let d = r * a.sin() * radius + u * a.cos() * radius;
                let from = want + (d + pl.n * 0.5) * s;
                let Some(h) = self.feel.ray(from, -pl.n, 0.95 * s).filter(|h| self.rough(h.entity, soil)) else {
                    continue;
                };
                if h.dist < 0.05 * s {
                    continue;
                }
                // Vorspringend und nach oben gewandt ist gut, weit weg ist schlecht
                let ledge = h.normal.dot(u).clamp(-0.4, 0.8);
                let out = ((h.pos - pl.p).dot(pl.n) / s).clamp(-0.15, 0.15);
                let score = ledge * if hand { 0.9 } else { 1.3 } + out * 1.5 - radius * 2.2;
                if best.as_ref().is_none_or(|b| score > b.0) {
                    best = Some((score, h));
                }
            }
        }
        let h = best?.1;
        Some((if hand { self.finger(&h, pl) } else { self.toe(&h, pl) }, h.entity))
    }
    /// Kleine Leiste gleich über der Stelle? Dann liegen die Finger oben auf, sonst drückt die Hand flach an.
    fn finger(&self, h: &crate::phys::Hit, pl: &Plane) -> Grip {
        let (u, s) = (pl.up(), self.s);
        let from = h.pos - pl.n * 0.03 * s + u * 0.13 * s;
        let top = self.feel.free(from, 0.01 * s).then(|| self.feel.ray(from, -u, 0.2 * s)).flatten();
        if let Some(t) = top.filter(|t| t.normal.dot(u) > 0.5) {
            let at = t.pos + pl.n * 0.03 * s;
            let face =
                self.feel.ray(at - u * 0.04 * s + pl.n * 0.2 * s, -pl.n, 0.35 * s).map_or(at, |f| f.pos + u * 0.04 * s);
            return Grip { at: face, out: pl.n, up: u, bend: 72.0, round: 0.0, w: 1.0 };
        }
        let out = (h.normal + pl.n * 0.6).normalize_or(pl.n);
        Grip { at: h.pos + h.normal * 0.004, out, up: u, bend: 22.0, round: 0.0, w: 1.0 }
    }
    fn toe(&self, h: &crate::phys::Hit, pl: &Plane) -> Grip {
        let sole = (h.normal * 0.55 + pl.up() * 0.9).normalize_or(Vec3::Y);
        sole_grip(h.pos + pl.n * 0.06 * self.s, sole, pl.n)
    }
}
