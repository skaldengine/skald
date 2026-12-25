//! Welcher Griff liegt unter der Maus?
use super::{Frame, Handle, sheet};
use crate::viewport::{Proj, Tool};
use egui::Pos2;
use glam::Vec3;

/// So nah muss die Maus einem Strich kommen
const NEAR: f32 = 7.0;
pub const BOX: f32 = 1.28;

pub fn find(p: &Proj, f: &Frame, m: Pos2) -> Option<Handle> {
    if f.tool == Tool::Rect {
        return sheet::find(p, f, m);
    }
    let mid = p.at(f.at)?;
    if mid.distance(m) > super::SIZE * 1.45 {
        return None;
    }
    match f.tool {
        Tool::Move => moving(p, f, m, mid),
        Tool::Rotate => turning(p, f, m, mid),
        Tool::Scale => scaling(p, f, m, mid),
        Tool::All => everything(p, f, m, mid),
        _ => None,
    }
}
fn everything(p: &Proj, f: &Frame, m: Pos2, mid: Pos2) -> Option<Handle> {
    if f.can.scale && mid.distance(m) < 10.0 {
        return Some(Handle::Grow);
    }
    let end = |i: usize| p.at(f.at + f.axis(i) * f.size * BOX).is_some_and(|q| q.distance(m) < 9.0);
    let scales = (0..3).filter(|i| f.can.scale && f.own && !f.faces(p, *i)).find(|i| end(*i));
    let ring = || turning(p, &inner(f), m, mid).filter(|h| *h != Handle::Roll);
    scales.map(Handle::Scale).or_else(|| moving(p, f, m, mid)).or_else(ring)
}
pub fn inner(f: &Frame) -> Frame {
    Frame { size: f.size * 0.78, ..*f }
}
fn moving(p: &Proj, f: &Frame, m: Pos2, mid: Pos2) -> Option<Handle> {
    if mid.distance(m) < 9.0 {
        return Some(Handle::Surface);
    }
    let quad = |i: usize| {
        let q: Option<Vec<Pos2>> = corners(f, i).iter().map(|c| p.at(*c)).collect();
        q.is_some_and(|q| inside(&q, m))
    };
    let plane = (0..3).filter(|i| shown(p, f, *i)).find(|i| quad(*i)).map(Handle::Plane);
    plane.or_else(|| axis(p, f, m, mid).map(Handle::Move))
}
fn scaling(p: &Proj, f: &Frame, m: Pos2, mid: Pos2) -> Option<Handle> {
    if !f.can.scale {
        return None;
    }
    if mid.distance(m) < 10.0 {
        return Some(Handle::Grow);
    }
    axis(p, f, m, mid).map(Handle::Scale)
}
fn axis(p: &Proj, f: &Frame, m: Pos2, mid: Pos2) -> Option<usize> {
    let far = |i: usize| Some(segment(m, mid, p.at(f.at + f.axis(i) * f.size)?));
    let all = (0..3).filter(|i| !f.faces(p, *i)).filter_map(|i| Some((i, far(i)?)));
    all.filter(|(_, d)| *d < NEAR).min_by(|a, b| a.1.total_cmp(&b.1)).map(|a| a.0)
}
fn turning(p: &Proj, f: &Frame, m: Pos2, mid: Pos2) -> Option<Handle> {
    if !f.can.turn {
        return None;
    }
    let ring = |i: usize| {
        let pts = arc(p, f, i);
        pts.windows(2).map(|w| segment(m, w[0], w[1])).fold(f32::MAX, f32::min)
    };
    let best = f.turns().map(|i| (i, ring(i))).min_by(|a, b| a.1.total_cmp(&b.1))?;
    if best.1 < NEAR {
        return Some(Handle::Turn(best.0));
    }
    let out = (mid.distance(m) - super::SIZE * 1.18).abs();
    (out < NEAR).then_some(Handle::Roll)
}

/// Ecken der kleinen Fläche zwischen zwei Achsen
pub fn corners(f: &Frame, i: usize) -> [Vec3; 4] {
    let (a, b) = f.plane(i);
    let (lo, hi) = (f.size * 0.26, f.size * 0.46);
    [(lo, lo), (hi, lo), (hi, hi), (lo, hi)].map(|(x, y)| f.at + a * x + b * y)
}
/// Eine Ebene, auf deren Kante man blickt, lässt sich nicht greifen
pub fn shown(p: &Proj, f: &Frame, i: usize) -> bool {
    (f.at - p.cam.pos).normalize_or_zero().dot(f.axis(i)).abs() > 0.12
}
/// Halbkreis auf der Seite des Auges
pub fn arc(p: &Proj, f: &Frame, i: usize) -> Vec<Pos2> {
    const N: usize = 48;
    let (u, v) = f.arc(p, i);
    let at = |k: usize| {
        let a = (k as f32 / N as f32 - 0.5) * std::f32::consts::PI;
        p.at(f.at + (u * a.cos() + v * a.sin()) * f.size)
    };
    (0..=N).filter_map(at).collect()
}
/// Abstand eines Punktes zu einer Strecke
pub fn segment(m: Pos2, a: Pos2, b: Pos2) -> f32 {
    let d = b - a;
    let t = ((m - a).dot(d) / d.length_sq().max(1e-6)).clamp(0.0, 1.0);
    m.distance(a + d * t)
}
pub fn inside(q: &[Pos2], m: Pos2) -> bool {
    let side = |i: usize| {
        let (a, b) = (q[i], q[(i + 1) % q.len()]);
        (b - a).rot90().dot(m - a) > 0.0
    };
    let first = side(0);
    (1..q.len()).all(|i| side(i) == first)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{pose::Can, viewport::Cam};
    use egui::{Rect, pos2, vec2};
    use glam::Quat;
    fn scene(tool: Tool) -> (Proj, Frame) {
        let cam = Cam::looking(Vec3::new(4.0, 3.0, 6.0), Vec3::ZERO, 50.0);
        let p = Proj::new(&cam, Rect::from_min_size(pos2(0.0, 0.0), vec2(1600.0, 900.0)));
        let can = Can { turn: true, scale: true };
        let (at, foot, axes) = (Vec3::ZERO, Vec3::ZERO, Quat::IDENTITY);
        let size = p.metre(at) * 86.0;
        (p, Frame { tool, at, foot, axes, own: true, sheet: None, can, size, flat: false })
    }
    #[test]
    fn a_rectangle_has_corners_edges_and_an_inside() {
        let (p, f) = scene(Tool::Rect);
        assert_eq!(find(&p, &f, p.at(f.at).unwrap()), None);
        let s = sheet::Sheet { lo: Vec3::splat(-1.0), hi: Vec3::splat(1.0), normal: 2 };
        let f = Frame { sheet: Some(s), ..f };
        for edge in sheet::EDGES {
            assert_eq!(find(&p, &f, p.at(s.spot(edge)).unwrap()), Some(Handle::Edge(edge)));
        }
        assert_eq!(find(&p, &f, p.at(s.spot([0, 0])).unwrap()), Some(Handle::Plane(2)));
        let fixed = Frame { can: Can { turn: false, scale: false }, ..f };
        assert_eq!(find(&p, &fixed, p.at(s.spot([0, 0])).unwrap()), Some(Handle::Plane(2)));
        assert_eq!(find(&p, &f, pos2(5.0, 5.0)), None);
    }
    #[test]
    fn every_handle_is_where_it_is_drawn() {
        let (p, f) = scene(Tool::Move);
        for i in 0..3 {
            let tip = p.at(f.at + f.axis(i) * f.size * 0.9).unwrap();
            assert_eq!(find(&p, &f, tip), Some(Handle::Move(i)));
            let c = corners(&f, i);
            assert_eq!(find(&p, &f, p.at((c[0] + c[2]) * 0.5).unwrap()), Some(Handle::Plane(i)));
        }
        assert_eq!(find(&p, &f, p.at(f.at).unwrap()), Some(Handle::Surface));
        assert_eq!(find(&p, &f, pos2(20.0, 20.0)), None);
        let (p, f) = scene(Tool::Rotate);
        for i in 0..3 {
            // Dort, wo kein anderer Kreis kreuzt
            let a = arc(&p, &f, i);
            assert_eq!(find(&p, &f, a[a.len() / 2 + 7]), Some(Handle::Turn(i)), "{i}");
        }
        let (p, f) = scene(Tool::All);
        assert_eq!(find(&p, &f, p.at(f.at).unwrap()), Some(Handle::Grow));
        for i in 0..3 {
            let on_axis = |k: f32| find(&p, &f, p.at(f.at + f.axis(i) * f.size * k).unwrap());
            assert_eq!((on_axis(BOX), on_axis(0.95)), (Some(Handle::Scale(i)), Some(Handle::Move(i))));
            let ring = arc(&p, &inner(&f), i);
            assert_eq!(find(&p, &f, ring[ring.len() / 2 + 7]), Some(Handle::Turn(i)), "{i}");
        }
    }
}
