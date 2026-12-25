use crate::{
    phys::{Build, Moved, Touch},
    world::{Entity, World},
};
use glam::{Quat, Vec3};

pub(super) fn level(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}
pub(super) fn yaw_of(d: Vec3) -> f32 {
    (-d.x).atan2(-d.z).to_degrees()
}
pub(super) fn dir_of(yaw: f32) -> Vec3 {
    Quat::from_rotation_y(yaw.to_radians()) * Vec3::NEG_Z
}
pub(super) fn wrap(a: f32) -> f32 {
    (a + 180.0).rem_euclid(360.0) - 180.0
}
pub(super) fn damp(rate: f32, dt: f32) -> f32 {
    1.0 - (-rate * dt).exp()
}
pub(super) fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
pub(super) fn stand(face: Vec3, up: Vec3) -> Quat {
    let up = up.normalize_or(Vec3::Y);
    let back = (up * face.dot(up) - face).try_normalize().unwrap_or_else(|| up.any_orthonormal_vector());
    Quat::from_mat3(&glam::Mat3::from_cols(up.cross(back), up, back))
}

#[derive(Clone, Debug)]
pub struct Me {
    pub id: u32,
    pub pos: Vec3,
    pub yaw: f32,
    pub vel: Vec3,
    pub grounded: bool,
    pub sliding: bool,
    pub s: f32,
    pub build: Build,
    pub nudge: Vec3,
    pub most: Option<f32>,
    pub root: [(Vec3, f32, f32); 4],
    pub bend: [Vec3; 4],
}
impl Me {
    pub fn read(e: &Entity) -> Self {
        let c = e.char.as_ref().unwrap();
        let s = (c.anim.rig.unit() * e.scale.x).max(0.02);
        Self {
            id: e.id,
            pos: e.pos,
            yaw: c.yaw,
            vel: c.vel + Vec3::Y * c.vy + c.stance.push,
            grounded: c.grounded,
            sliding: c.stance.sliding,
            s,
            build: c.build(e.id, e.scale.x),
            nudge: Vec3::ZERO,
            most: None,
            root: [0, 1, 2, 3].map(|k| {
                let (p, long, high) = c.anim.span(k, e.scale.x);
                (p - e.pos, long, high)
            }),
            bend: ["fore_l", "fore_r", "shin_l", "shin_r"].map(|n| c.anim.bone_pos(n).map_or(Vec3::Y, |p| p - e.pos)),
        }
    }
}

pub(super) const FLING: f32 = 15.0;

#[derive(Clone, Copy)]
pub struct Ctx<'a> {
    pub w: &'a World,
    pub feel: Touch<'a>,
    pub dt: f32,
    pub s: f32,
    pub new: bool,
    pub owed: Option<Moved>,
}
impl<'a> Ctx<'a> {
    pub fn new(w: &'a World, me: &Me) -> Self {
        let feel = Touch { phys: &w.phys, height: w.height.as_deref(), own: me.id };
        Self { w, feel, dt: w.dt.max(1e-4), s: me.s, new: false, owed: None }
    }
    pub fn climb(&self, id: u32) -> Option<bool> {
        self.w.get(id).and_then(|e| e.climb)
    }
    pub fn floor(&self, p: Vec3, down: f32) -> Option<(Vec3, Vec3)> {
        self.feel.ray(p, Vec3::NEG_Y, down).map(|h| (h.pos, h.normal))
    }
    pub fn fits(&self, b: &Build, feet: Vec3) -> bool {
        self.w.phys.fits(b, feet)
    }
    pub fn carry(&self, id: u32) -> Option<Moved> {
        if id == 0 || self.new {
            return None;
        }
        self.owed.filter(|o| o.id == id).or_else(|| self.w.phys.moved_of(id))
    }
    pub fn ride(&self, id: u32, p: Vec3) -> Vec3 {
        self.carry(id).map_or(Vec3::ZERO, |m| (m.carry(p) - p) / self.dt).clamp_length_max(FLING)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bodies_face_and_stand() {
        let q = stand(Vec3::NEG_Z, Vec3::Y);
        assert!(q.angle_between(Quat::IDENTITY) < 1e-3);
        let q = stand(dir_of(70.0), Vec3::Y);
        assert!((q * Vec3::NEG_Z).distance(dir_of(70.0)) < 1e-4 && (yaw_of(q * Vec3::NEG_Z) - 70.0).abs() < 1e-2);
        let q = stand(Vec3::NEG_Z, Vec3::new(0.0, 1.0, 1.0));
        assert!((q * Vec3::Y).distance(Vec3::new(0.0, 0.5f32.sqrt(), 0.5f32.sqrt())) < 1e-4);
    }
}
