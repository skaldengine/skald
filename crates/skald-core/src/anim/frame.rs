use super::{animator::Input, rig::Rig, tread::Probe};
use glam::{Quat, Vec3};

#[derive(Clone, Copy, Debug)]
pub struct Footfall {
    pub pos: Vec3,
    pub yaw: f32,
    pub right: bool,
    pub force: f32,
    pub on: u32,
}
pub(super) type Ground<'a> = &'a dyn Fn(f32, f32) -> (f32, Vec3);
pub(super) struct Frame<'a> {
    pub rig: &'a Rig,
    pub i: &'a Input,
    pub dt: f32,
    pub ground: Ground<'a>,
    pub probe: Option<Probe<'a>>,
    pub u: f32,
    pub ry: Quat,
}
impl Frame<'_> {
    #[inline]
    pub fn root(&self, v: Vec3) -> Vec3 {
        self.i.pos + self.ry * v
    }
    #[inline]
    pub fn off(&self, c: usize, p: usize) -> Vec3 {
        (self.rig.bind[c] - self.rig.bind[p]) * self.i.scale
    }
}
