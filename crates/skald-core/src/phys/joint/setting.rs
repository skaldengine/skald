//! Was sich an einem Gelenk verstellen lässt: Motor, Länge und Halt. So kommt es in den Spielstand.
use super::{Kind, LIN, Link, Phys};
use rapier3d::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Setting {
    /// Ziel, Geschwindigkeit, Steifigkeit, Dämpfung und größte Kraft
    motor: Option<[f32; 5]>,
    /// Länge eines Seils in m
    long: Option<f32>,
    strength: f32,
}
fn axis(l: &Link) -> JointAxis {
    if l.kind == Kind::Turn { JointAxis::AngX } else { JointAxis::LinX }
}
impl Phys {
    /// Nummer des jüngsten Gelenks
    pub fn last_joint(&self) -> u32 {
        self.joints.next
    }
    /// Wie es gerade eingestellt ist, `None` wenn es das Gelenk nicht mehr gibt
    pub fn joint_setting(&self, id: u32) -> Option<Setting> {
        let l = self.joints.list.get(&id)?;
        let j = &self.w.impulse_joints.get(l.joint)?.data;
        let motor = j.motor(axis(l)).map(|m| [m.target_pos, m.target_vel, m.stiffness, m.damping, m.max_force]);
        let long = j.limits(JointAxis::LinX).filter(|_| j.coupled_axes.contains(LIN)).map(|l| l.max);
        Some(Setting { motor, long, strength: l.strength })
    }
    pub fn set_joint(&mut self, id: u32, s: &Setting) {
        let Some(l) = self.joints.list.get_mut(&id) else { return };
        let Some(j) = self.w.impulse_joints.get_mut(l.joint, true) else { return };
        l.strength = s.strength;
        if let Some([pos, vel, stiffness, damping, force]) = s.motor {
            j.data.set_motor(axis(l), pos, vel, stiffness, damping);
            j.data.set_motor_max_force(axis(l), force);
        }
        if let Some(m) = s.long.filter(|_| j.data.coupled_axes.contains(LIN)) {
            j.data.set_limits(JointAxis::LinX, [0.0, m.max(0.0)]);
        }
    }
}
