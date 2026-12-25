use super::{Frame, Handle, hit};
use crate::{
    arrange::{self, Bounds},
    editor::Cx,
    pose::Change,
    viewport::Proj,
};
use egui::Pos2;
use glam::{Affine3A, Quat, Vec3};
use skald_edit::Item;

const CORNER: f32 = 9.0;
const NEAR: f32 = 6.0;
const FLAT: f32 = 1e-4;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Sheet {
    pub lo: Vec3,
    pub hi: Vec3,
    pub normal: usize,
}
impl Sheet {
    pub fn of(cx: &Cx, items: &[Item], p: &Proj, at: Vec3, axes: Quat, flat: bool) -> Option<Self> {
        let into = Affine3A::from_rotation_translation(axes, at).inverse();
        let all: Vec<Bounds> = items.iter().filter_map(|i| arrange::within(cx, *i, into)).collect();
        let b = Bounds::of(all.iter().flat_map(|b| [b.lo, b.hi]))?;
        let eye = axes.inverse() * p.cam.forward();
        let normal = if flat { 2 } else { (0..3).max_by(|a, b| eye[*a].abs().total_cmp(&eye[*b].abs()))? };
        Some(Self { lo: b.lo, hi: b.hi, normal })
    }
    pub fn sides(&self) -> [usize; 2] {
        [(self.normal + 1) % 3, (self.normal + 2) % 3]
    }
    pub fn spot(&self, edge: [i8; 2]) -> Vec3 {
        let mut out = (self.lo + self.hi) * 0.5;
        for (k, s) in self.sides().into_iter().zip(edge) {
            out[k] = [self.lo[k], out[k], self.hi[k]][(s + 1) as usize];
        }
        out
    }
    pub fn stretch(&self, edge: [i8; 2], by: Vec3, even: bool, step: impl Fn(f32) -> f32) -> (Vec3, Vec3) {
        let (from, to) = (self.spot(edge), self.spot(edge.map(|s| -s)));
        let mut scale = Vec3::ONE;
        for (k, s) in self.sides().into_iter().zip(edge) {
            let size = from[k] - to[k];
            if s != 0 && size.abs() > FLAT {
                scale[k] = ((size + step(by[k])) / size).max(0.01);
            }
        }
        if even && !edge.contains(&0) {
            let most =
                self.sides().map(|k| scale[k]).into_iter().max_by(|a, b| (a - 1.0).abs().total_cmp(&(b - 1.0).abs()));
            scale = Vec3::splat(most.unwrap_or(1.0));
        }
        (to, scale)
    }
}
pub const EDGES: [[i8; 2]; 8] = [[-1, -1], [1, -1], [1, 1], [-1, 1], [0, -1], [1, 0], [0, 1], [-1, 0]];

pub fn points(p: &Proj, f: &Frame, s: &Sheet) -> [Option<Pos2>; 8] {
    EDGES.map(|e| p.at(f.at + f.axes * s.spot(e)))
}
pub fn find(p: &Proj, f: &Frame, m: Pos2) -> Option<Handle> {
    let s = f.sheet?;
    let all = points(p, f, &s);
    let near = |i: usize| all[i].filter(|q| f.can.scale && q.distance(m) < CORNER).map(|_| Handle::Edge(EDGES[i]));
    if let Some(h) = (0..8).find_map(near) {
        return Some(h);
    }
    let corners: Vec<Pos2> = all[..4].iter().copied().collect::<Option<_>>()?;
    let line =
        |i: usize| (hit::segment(m, corners[i], corners[(i + 1) % 4]) < NEAR).then_some(Handle::Edge(EDGES[4 + i]));
    let edge = (0..4).filter(|_| f.can.scale).find_map(line);
    edge.or_else(|| hit::inside(&corners, m).then_some(Handle::Plane(s.normal)))
}
pub fn change(f: &Frame, edge: [i8; 2], by: Vec3, even: bool, step: impl Fn(f32) -> f32) -> Option<Change> {
    let (to, scale) = f.sheet?.stretch(edge, f.axes.inverse() * by, even, step);
    Some(Change { scale, ..Change::at(f.at + f.axes * to, f.axes) })
}

#[cfg(test)]
mod tests {
    use super::*;
    const S: Sheet = Sheet { lo: Vec3::new(-1.0, 0.0, -0.5), hi: Vec3::new(3.0, 2.0, 0.5), normal: 2 };
    #[test]
    fn the_other_side_stays() {
        let (to, scale) = S.stretch([1, 0], Vec3::new(4.0, 9.0, 0.0), false, |v| v);
        assert_eq!((to.x, scale), (-1.0, Vec3::new(2.0, 1.0, 1.0)));
        let (to, scale) = S.stretch([-1, 1], Vec3::new(2.0, 1.0, 0.0), false, |v| v);
        assert_eq!((to.x, to.y, scale), (3.0, 0.0, Vec3::new(0.5, 1.5, 1.0)));
    }
    #[test]
    fn a_corner_can_keep_the_proportions() {
        let (_, scale) = S.stretch([1, 1], Vec3::new(4.0, 0.1, 0.0), true, |v| v);
        assert_eq!(scale, Vec3::splat(2.0));
        let (_, scale) = S.stretch([1, 1], Vec3::new(-90.0, 0.0, 0.0), false, |v| v);
        assert_eq!(scale, Vec3::new(0.01, 1.0, 1.0));
    }
    #[test]
    fn what_is_flat_does_not_grow() {
        let flat = Sheet { hi: Vec3::new(3.0, 0.0, 0.5), ..S };
        assert_eq!(flat.stretch([0, 1], Vec3::Y, false, |v| v).1, Vec3::ONE);
    }
}
