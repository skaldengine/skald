use anyhow::{Result, ensure};
use glam::Vec2;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Deserialize, Serialize, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum BodyKind {
    #[default]
    Solid,
    Mover,
    Loose,
    Trigger,
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum BodyShape {
    #[default]
    Box,
    Circle,
}
#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct BodyDesc {
    pub kind: BodyKind,
    pub shape: BodyShape,
    pub size: [f32; 2],
    pub offset: Option<[f32; 2]>,
    pub one_way: bool,
    pub shadow: bool,
    pub gravity: f32,
    pub mass: f32,
    pub bounce: f32,
    pub friction: f32,
    pub spin: bool,
    pub drag: f32,
    pub buoyancy: f32,
    pub corner: f32,
    pub step: f32,
    pub apart: f32,
    pub push: f32,
    pub only: String,
}
impl Default for BodyDesc {
    fn default() -> Self {
        Self {
            kind: BodyKind::Solid,
            shape: BodyShape::Box,
            size: [1.0; 2],
            offset: None,
            one_way: false,
            shadow: false,
            gravity: 1.0,
            mass: 0.0,
            bounce: 0.1,
            friction: 0.6,
            spin: true,
            drag: 0.1,
            buoyancy: 1.6,
            corner: 0.2,
            step: 0.0,
            apart: 0.0,
            push: 200.0,
            only: String::new(),
        }
    }
}
impl BodyDesc {
    pub fn check(&self) -> Result<()> {
        ensure!(self.size.iter().all(|s| *s > 0.0), "body.size has to be larger than 0");
        ensure!(!self.one_way || self.kind == BodyKind::Solid, "body.one_way only works with kind = \"solid\"");
        ensure!(self.only.is_empty() || self.kind == BodyKind::Trigger, "body.only only works with kind = \"trigger\"");
        ensure!(self.push >= 0.0, "body.push is a force in newtons and cannot be below 0");
        ensure!(self.kind != BodyKind::Mover || self.shape == BodyShape::Box, "a mover is always a box, remove shape");
        Ok(())
    }
    pub fn half(&self, scale: Vec2) -> Vec2 {
        Vec2::from(self.size) * 0.5 * scale.abs()
    }
    pub fn mid(&self, scale: Vec2) -> Vec2 {
        Vec2::from(self.offset.unwrap_or([0.0, self.size[1] * 0.5])) * scale.abs()
    }
    pub fn outline(&self, scale: Vec2, angle: f32) -> Vec<Vec2> {
        let (h, r) = (self.half(scale), Vec2::from_angle(angle));
        match self.shape {
            BodyShape::Box => {
                [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|c| r.rotate(Vec2::from(c) * h)).to_vec()
            }
            BodyShape::Circle => {
                (0..16).map(|i| Vec2::from_angle(i as f32 / 16.0 * std::f32::consts::TAU) * h.x).collect()
            }
        }
    }
}

#[derive(Clone, Deserialize, Serialize, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct JointDesc {
    pub kind: JointKind,
    pub a: String,
    pub b: String,
    pub at_a: [f32; 2],
    pub at_b: [f32; 2],
    pub at: Option<[f32; 2]>,
    pub length: Option<f32>,
    pub stiffness: f32,
    pub damping: f32,
    pub limits: Option<[f32; 2]>,
    pub axis: [f32; 2],
    pub motor: f32,
    pub force: f32,
    pub sprite: String,
    pub layer: String,
}
#[derive(Clone, Copy, Deserialize, Serialize, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum JointKind {
    #[default]
    Hinge,
    Rope,
    Spring,
    Weld,
    Slide,
}
impl Default for JointDesc {
    fn default() -> Self {
        Self {
            kind: JointKind::Hinge,
            a: String::new(),
            b: String::new(),
            at_a: [0.0; 2],
            at_b: [0.0; 2],
            at: None,
            length: None,
            stiffness: 60.0,
            damping: 4.0,
            limits: None,
            axis: [1.0, 0.0],
            motor: 0.0,
            force: 1000.0,
            sprite: String::new(),
            layer: String::new(),
        }
    }
}
impl JointDesc {
    pub fn check(&self) -> Result<()> {
        ensure!(!self.a.is_empty(), "[[link]] needs a, the name of a loose body");
        ensure!(self.b.is_empty() != self.at.is_none(), "[[link]] needs either b, a name, or at, a point in the world");
        ensure!(self.kind != JointKind::Slide || Vec2::from(self.axis).length() > 1e-4, "[[link]] axis has no length");
        Ok(())
    }
}
