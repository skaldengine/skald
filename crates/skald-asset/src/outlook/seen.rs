//! Was sieht jemand, der rings um einen Ort steht oder über ihm fliegt? Innenwände, Böden unter Dächern und alles
//! Verdeckte brauchen in der Fernsicht weder Dreiecke noch Textur.
use super::{Tri, raster::raster};
use glam::{Vec2, Vec3};
use rayon::prelude::*;

/// Höhe über dem Horizont in Grad, und aus wie vielen Richtungen ringsum
const VIEWS: [(f32, usize); 4] = [(4.0, 12), (28.0, 12), (58.0, 6), (90.0, 1)];
/// Mehr Felder hat kein Bild an einer Kante
const MOST: f32 = 2048.0;

/// Blickrichtung, rechts und oben im Bild
struct View([Vec3; 3]);
impl View {
    fn all() -> Vec<Self> {
        let one = |up: f32, turn: f32| {
            let (a, b) = (up.to_radians(), turn.to_radians());
            let dir = -Vec3::new(a.cos() * b.sin(), a.sin(), a.cos() * b.cos());
            let right = Vec3::new(b.cos(), 0.0, -b.sin());
            Self([dir, right, right.cross(dir)])
        };
        let ring =
            |&(up, n): &(f32, usize)| (0..n).map(|k| one(up, (k as f32 + up * 0.01) * 360.0 / n as f32)).collect();
        VIEWS.iter().flat_map(|v| -> Vec<Self> { ring(v) }).collect()
    }
    fn flat(&self, p: Vec3) -> Vec2 {
        Vec2::new(p.dot(self.0[1]), p.dot(self.0[2]))
    }
}

/// Je Dreieck: Ist es von irgendwo dort zu sehen? `step`: Kante eines Feldes in Metern
pub(super) fn seen(tris: &[Tri], step: f32) -> Vec<bool> {
    let none = || vec![false; tris.len()];
    let either = |mut a: Vec<bool>, b: Vec<bool>| {
        a.iter_mut().zip(b).for_each(|(a, b)| *a |= b);
        a
    };
    View::all().par_iter().map(|v| from(tris, v, step)).reduce(none, either)
}
fn from(tris: &[Tri], v: &View, step: f32) -> Vec<bool> {
    let mut found = vec![false; tris.len()];
    let points = || tris.iter().flat_map(|t| t.pos).map(|p| v.flat(p));
    let (low, high) = points().fold((Vec2::MAX, Vec2::MIN), |(l, h), p| (l.min(p), h.max(p)));
    if tris.is_empty() {
        return found;
    }
    let step = step.max((high - low).max_element() / MOST);
    let size = ((high - low) / step).ceil() + 1.0;
    let [w, h] = [size.x as usize, size.y as usize];
    let mut near = vec![(f32::MAX, u32::MAX); w * h];
    let deep = |p: Vec3| p.dot(v.0[0]);
    for (n, t) in tris.iter().enumerate() {
        let d = Vec3::from_array(t.pos.map(deep));
        raster(t.pos.map(|p| (v.flat(p) - low) / step), [w, h], 0.0, |x, y, k, _| {
            let (z, at) = (k.dot(d), &mut near[y * w + x]);
            if z < at.0 {
                *at = (z, n as u32);
            }
        });
    }
    near.iter().filter(|n| n.1 != u32::MAX).for_each(|n| found[n.1 as usize] = true);
    // Was kleiner ist als ein Feld, trifft vielleicht keine Mitte: Dann zählt, ob an seiner Stelle etwas davor steht
    for (t, f) in tris.iter().zip(&mut found).filter(|(t, f)| !**f && t.face().dot(v.0[0]) < 0.0) {
        let mid = t.middle();
        let c = (v.flat(mid) - low) / step;
        *f = deep(mid) <= near[(c.y as usize).min(h - 1) * w + (c.x as usize).min(w - 1)].0 + step;
    }
    found
}

#[cfg(test)]
mod tests {
    use super::{super::tests::block, *};
    #[test]
    fn nobody_sees_the_box_inside_the_box() {
        let mut all = block(Vec3::ZERO, 10.0, 0);
        let outer = all.len();
        all.extend(block(Vec3::ZERO, 4.0, 1));
        let s = seen(&all, 0.25);
        // Den Boden sieht auch niemand
        let below = |t: &Tri| t.face().y < -0.9;
        for (k, (t, s)) in all.iter().zip(&s).enumerate() {
            assert_eq!(*s, k < outer && !below(t), "triangle {k}");
        }
    }
}
