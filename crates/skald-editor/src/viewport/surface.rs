//! Flächen und Ecken der Dinge unter der Maus, aus ihren echten Dreiecken. Zum Aufsetzen und Einrasten.
use super::Proj;
use crate::editor::Cx;
use egui::Pos2;
use glam::{Mat4, Vec3};
use skald_core::{assets::Assets, world::World};
use std::{collections::HashSet, sync::Arc};

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub pos: Vec3,
    pub normal: Vec3,
    pub dist: f32,
}
type Tris = Arc<Vec<[Vec3; 3]>>;
/// So viele Dinge werden genau geprüft, die nächsten zuerst
const MOST: usize = 24;

/// Dinge, deren Kugel der Strahl trifft: Abstand, Lage, Dreiecke
pub(super) fn near(cx: &Cx, o: Vec3, d: Vec3, extra: f32, want: impl Fn(u32) -> bool) -> Vec<(f32, Mat4, Tris)> {
    let Some(l) = &cx.live else { return vec![] };
    let (a, w): (&Assets, _) = (l.a, l.game.world.borrow());
    let mut all: Vec<(f32, Mat4, &str)> = vec![];
    for e in w.entities.iter().filter(|e| e.visible && !e.model.is_empty() && e.char.is_none() && want(e.id)) {
        let Some(m) = a.models.get(&e.model) else { continue };
        let x = e.xform();
        let (mid, r) = (x.transform_point3(m.center), m.radius * e.scale.abs().max_element());
        let t = (mid - o).dot(d).max(0.0);
        if (o + d * t).distance(mid) <= r + extra * t {
            all.push(((t - r).max(0.0), x, &e.model));
        }
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all.truncate(MOST);
    all.into_iter().filter_map(|(t, x, m)| Some((t, x, a.surface(m).ok()?))).collect()
}
/// Erste Fläche auf dem Strahl: Dinge, Gelände, sonst die Ebene y = 0. `skip`: gehört selbst zur Auswahl. Wie überall
/// zählt alles in den Achsen, in denen gearbeitet wird
pub fn ray(cx: &Cx, o: Vec3, d: Vec3, skip: &HashSet<u32>) -> Option<Hit> {
    if cx.ed.look.flat {
        let k = -o.z / d.z;
        return (k > 0.0).then(|| Hit { pos: (o + d * k).with_z(0.0), normal: Vec3::Y, dist: k });
    }
    let f = &cx.ed.look.frame;
    let h = cast_world(cx, f.out(o), f.dir_out(d), skip)?;
    Some(Hit { pos: f.into_axes(h.pos), normal: f.dir_into(h.normal), dist: h.dist / f.scale })
}
fn cast_world(cx: &Cx, o: Vec3, d: Vec3, skip: &HashSet<u32>) -> Option<Hit> {
    let mut best: Option<Hit> = None;
    for (t, x, tris) in near(cx, o, d, 0.0, |id| !skip.contains(&id)) {
        if best.is_some_and(|b| b.dist < t) {
            break;
        }
        let inv = x.inverse();
        let (lo, ld) = (inv.transform_point3(o), inv.transform_vector3(d));
        if let Some((k, n)) = cast(&tris, lo, ld)
            && best.is_none_or(|b| k < b.dist)
        {
            let n = inv.transpose().transform_vector3(n).normalize_or(Vec3::Y);
            best = Some(Hit { pos: o + d * k, normal: if n.dot(d) > 0.0 { -n } else { n }, dist: k });
        }
    }
    let l = cx.live.as_ref()?;
    let w = l.game.world.borrow();
    let far = best.map_or(2000.0, |b| b.dist);
    if let Some(h) = &w.height
        && let Some(g) = w.phys.ray(o, d, far, Some(h)).filter(|g| g.entity == 0 && g.dist < far)
    {
        best = Some(Hit { pos: g.pos, normal: g.normal, dist: g.dist });
    }
    best.or_else(|| {
        let k = -o.y / d.y;
        (k > 0.0 && k < 500.0).then(|| Hit { pos: o + d * k, normal: Vec3::Y, dist: k })
    })
}
/// Nur der Boden, auch durch Bäume und Häuser hindurch
pub fn soil(cx: &Cx, o: Vec3, d: Vec3) -> Option<Vec3> {
    let f = &cx.ed.look.frame;
    let w = cx.live.as_ref()?.game.world.borrow();
    Some(f.into_axes(fall(&w, f.out(o), f.dir_out(d))?))
}
fn fall(w: &World, o: Vec3, d: Vec3) -> Option<Vec3> {
    let over = |t: f32| {
        let q = o + d * t;
        q.y - w.ground(q.x, q.z)
    };
    let (mut low, mut t) = (0.0, 0.0);
    for _ in 0..600 {
        let h = over(t);
        if h < 0.0 {
            // Von unten sieht man ihn nicht
            if t == 0.0 {
                return None;
            }
            for _ in 0..24 {
                let mid = (low + t) * 0.5;
                if over(mid) < 0.0 { t = mid } else { low = mid }
            }
            return Some(o + d * low);
        }
        low = t;
        // Steiler als hier angenommen ist kaum ein Hang
        t += (h * 0.4).max(0.3 + t * 0.002);
        if t > 6000.0 {
            break;
        }
    }
    None
}
/// Strahl und Dreiecke im Raum des Modells. `d` ist nicht normiert, das Ergebnis gilt deshalb auch in der Welt
pub(super) fn cast(tris: &[[Vec3; 3]], o: Vec3, d: Vec3) -> Option<(f32, Vec3)> {
    let mut best: Option<(f32, Vec3)> = None;
    for [a, b, c] in tris {
        let (e, f) = (*b - *a, *c - *a);
        let p = d.cross(f);
        let k = e.dot(p);
        if k.abs() < 1e-12 {
            continue;
        }
        let s = o - *a;
        let u = s.dot(p) / k;
        let q = s.cross(e);
        let v = d.dot(q) / k;
        let t = f.dot(q) / k;
        if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > 1e-4 && best.is_none_or(|b| t < b.0) {
            best = Some((t, e.cross(f)));
        }
    }
    best
}
/// Ecke, die auf dem Bildschirm am nächsten an der Maus liegt. Auch die Mitte einer Kante oder einer viereckigen Seite
/// zählt, aber eine Ecke daneben geht vor
pub fn vertex(cx: &Cx, p: &Proj, m: Pos2, want: impl Fn(u32) -> bool, reach: f32) -> Option<Vec3> {
    let (o, d) = p.ray(m);
    let per_metre = p.metre(o + d) * reach;
    let f = &cx.ed.look.frame;
    let mut best: Option<(f32, Vec3)> = None;
    for (_, x, tris) in near(cx, f.out(o), f.dir_out(d), per_metre, want) {
        let mid = |t: &[Vec3; 3]| [(t[0] + t[1]) * 0.5, (t[1] + t[2]) * 0.5, (t[2] + t[0]) * 0.5];
        let ends = tris.iter().flatten().map(|v| (*v, 0.0));
        for (v, less) in ends.chain(tris.iter().flat_map(|t| mid(t).map(|v| (v, 5.0)))) {
            let w = f.into_axes(x.transform_point3(v));
            let Some(at) = p.at(w) else { continue };
            // Von zwei Ecken hintereinander die vordere
            let far = at.distance(m);
            let rank = far + less + w.distance(o) * 0.02;
            if far < reach && best.is_none_or(|b| rank < b.0) {
                best = Some((rank, w));
            }
        }
    }
    best.map(|b| b.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_ray_meets_the_nearest_triangle() {
        let at = |y: f32| [Vec3::new(-1.0, y, -1.0), Vec3::new(1.0, y, -1.0), Vec3::new(0.0, y, 2.0)];
        let (t, n) = cast(&[at(0.0), at(1.0)], Vec3::new(0.0, 5.0, 0.0), Vec3::NEG_Y).unwrap();
        assert!((t - 4.0).abs() < 1e-5 && n.normalize().y.abs() > 0.99);
        assert!(cast(&[at(0.0)], Vec3::new(3.0, 5.0, 0.0), Vec3::NEG_Y).is_none());
    }
}
