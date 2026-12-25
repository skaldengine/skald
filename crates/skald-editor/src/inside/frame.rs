use crate::{editor::Editor, pose::Pose};
use glam::{Affine3A, Quat, Vec3};
use skald_core::world::World;
use skald_edit::Spot;
use std::ops::Deref;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Frame {
    pos: Vec3,
    rot: Quat,
    pub scale: f32,
    pub lift: f32,
    pub spot: Spot,
}
impl Default for Frame {
    fn default() -> Self {
        Self { pos: Vec3::ZERO, rot: Quat::IDENTITY, scale: 1.0, lift: 0.0, spot: Spot::default() }
    }
}
impl Frame {
    pub fn new(spot: Spot, lift: f32) -> Self {
        let pos = spot.pos.as_vec3() + Vec3::Y * lift;
        Self { pos, rot: spot.rot.as_quat(), scale: spot.scale as f32, lift, spot }
    }
    pub fn out(&self, p: Vec3) -> Vec3 {
        self.pos + self.rot * (p * self.scale)
    }
    pub fn into_axes(&self, p: Vec3) -> Vec3 {
        self.rot.inverse() * (p - self.pos) / self.scale
    }
    pub fn dir_out(&self, d: Vec3) -> Vec3 {
        self.rot * d
    }
    pub fn dir_into(&self, d: Vec3) -> Vec3 {
        self.rot.inverse() * d
    }
    pub fn turn_out(&self, q: Quat) -> Quat {
        self.rot * q
    }
    pub fn turn_into(&self, q: Quat) -> Quat {
        self.rot.inverse() * q
    }
    pub fn pose_out(&self, p: &Pose) -> Pose {
        Pose { pos: self.out(p.pos), rot: self.turn_out(p.rot), scale: p.scale * self.scale, ground: p.ground }
    }
    pub fn pose_into(&self, p: &Pose) -> Pose {
        Pose { pos: self.into_axes(p.pos), rot: self.turn_into(p.rot), scale: p.scale / self.scale, ground: p.ground }
    }
    pub fn matrix(&self) -> Affine3A {
        Affine3A::from_scale_rotation_translation(Vec3::splat(self.scale), self.rot, self.pos)
    }
    pub fn floor(&self, w: &World, x: f32, z: f32) -> f32 {
        let p = self.out(Vec3::new(x, 0.0, z));
        (w.ground(p.x, p.z) - self.pos.y) / self.scale
    }
    pub fn rise(&self, w: &World, x: f32, z: f32) -> f32 {
        let p = self.out(Vec3::new(x, 0.0, z));
        (w.ground(p.x, p.z) - self.lift) / self.scale
    }
}

#[derive(Clone, Copy)]
pub struct View<'a> {
    w: &'a World,
    f: Frame,
    names: &'a str,
}
impl Deref for View<'_> {
    type Target = World;
    fn deref(&self) -> &World {
        self.w
    }
}
impl<'a> View<'a> {
    pub fn new(w: &'a World, ed: &'a Editor) -> Self {
        Self { w, f: ed.look.frame, names: ed.docs.inside.as_ref().map_or("", |i| i.names.as_str()) }
    }
    pub fn ground(&self, x: f32, z: f32) -> f32 {
        self.f.floor(self.w, x, z)
    }
    pub fn rise(&self, x: f32, z: f32) -> f32 {
        self.f.rise(self.w, x, z)
    }
    pub fn axes(&self, name: &str) -> Option<Affine3A> {
        if name.is_empty() {
            return Some(Affine3A::IDENTITY);
        }
        let own = self.w.end(&format!("{}{name}", self.names));
        let (p, q) = self.w.end_at(own.or_else(|_| self.w.end(name)).ok()?)?;
        Some(Affine3A::from_rotation_translation(self.f.turn_into(q), self.f.into_axes(p)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::DVec3;
    #[test]
    fn a_frame_leads_out_and_back() {
        let f = Frame::new(Spot::new(DVec3::new(3.0, 0.5, -2.0), [90.0, 0.0, 0.0], 2.0), 1.0);
        assert!(f.out(Vec3::X).distance(Vec3::new(3.0, 1.5, -4.0)) < 1e-5, "{}", f.out(Vec3::X));
        let p =
            Pose { pos: Vec3::new(1.0, 2.0, 3.0), rot: Quat::from_rotation_x(0.4), scale: Vec3::ONE, ground: false };
        let q = f.pose_into(&f.pose_out(&p));
        assert!(q.pos.distance(p.pos) < 1e-5 && q.rot.abs_diff_eq(p.rot, 1e-5) && q.scale.distance(p.scale) < 1e-5);
        assert!(f.matrix().transform_point3(p.pos).distance(f.out(p.pos)) < 1e-5);
    }
}
