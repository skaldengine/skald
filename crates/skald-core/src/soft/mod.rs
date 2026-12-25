mod make;
mod shape;
mod solve;
#[cfg(test)]
mod tests;

pub use make::knots;
pub use skald_scene::PinDesc;

use crate::phys::End;
use glam::{Quat, Vec3};
use skald_asset::weave::Weave;
use std::sync::Arc;

pub type Dq = [[f32; 4]; 3];

#[derive(Clone, Copy, Debug)]
struct Edge {
    a: u32,
    b: u32,
    len: f32,
    soft: f32,
    bend: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hold {
    World,
    Thing(End),
    Wearer,
}
#[derive(Clone, Copy, Debug)]
pub struct Pin {
    pub knot: u32,
    pub to: Hold,
    pub at: Vec3,
    pub group: u32,
}
#[derive(Clone, Copy, Debug)]
pub struct Limb {
    pub a: [Vec3; 2],
    pub b: [Vec3; 2],
    pub r: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Wall {
    pub knot: u32,
    pub at: Vec3,
    pub normal: Vec3,
    pub vel: Vec3,
}
pub struct Air<'a> {
    pub dt: f32,
    pub time: f32,
    pub gravity: Vec3,
    pub wind: Vec3,
    pub limbs: &'a [Limb],
    pub walls: &'a [Wall],
}

#[derive(Clone)]
pub struct Cloth {
    pub weave: Arc<Weave>,
    pub p: Vec<Vec3>,
    pub v: Vec<Vec3>,
    old: Vec<Vec3>,
    w: Vec<f32>,
    heft: Vec<f32>,
    edges: Vec<Edge>,
    tris: Vec<[u32; 3]>,
    pub pins: Vec<Pin>,
    pub groups: Vec<String>,
    goal: Vec<[Vec3; 2]>,
    tether: Vec<(u32, f32)>,
    pub torn: Vec<u32>,
    rest: Vec<(Quat, u32)>,
    pub scale: f32,
    pub bones: Vec<Dq>,
    pub wind: f32,
    pub tear: f32,
    pub rips: Vec<Vec3>,
}

impl Cloth {
    pub fn len(&self) -> usize {
        self.p.len()
    }
    pub fn is_empty(&self) -> bool {
        self.p.is_empty()
    }
    pub fn bounds(&self) -> (Vec3, Vec3) {
        self.p.iter().fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(*p), h.max(*p)))
    }
    pub fn threads(&self) -> impl Iterator<Item = (Vec3, Vec3)> {
        self.edges.iter().filter(|e| !e.bend).map(|e| (self.p[e.a as usize], self.p[e.b as usize]))
    }
    pub fn is_torn(&self, t: usize) -> bool {
        self.torn.get(t / 32).is_some_and(|w| w >> (t % 32) & 1 != 0)
    }
}
