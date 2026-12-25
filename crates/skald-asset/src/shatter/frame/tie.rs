use super::{Link, Move, Node};
use glam::{DMat3, DVec3};

const SHEAR: f64 = 0.4;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stress {
    pub pull: f32,
    pub shear: f32,
    pub press: f32,
    pub squeeze: f32,
}

#[derive(Clone, Copy)]
pub(super) struct Tie {
    pub a: u32,
    pub b: u32,
    pub arm_a: DVec3,
    pub arm_b: DVec3,
    dir: DVec3,
    firm: f64,
    area: f64,
}
fn cross(v: DVec3) -> DMat3 {
    DMat3::from_cols(v.cross(DVec3::X), v.cross(DVec3::Y), v.cross(DVec3::Z))
}
fn outer(v: DVec3) -> DMat3 {
    DMat3::from_cols(v * v.x, v * v.y, v * v.z)
}

impl Tie {
    pub fn new(nodes: &[Node], l: &Link) -> Self {
        let (a, b, at) = (nodes[l.a as usize].at.as_dvec3(), nodes[l.b as usize].at.as_dvec3(), l.at.as_dvec3());
        let area = (l.area as f64).max(1e-6);
        let dir = l.dir.as_dvec3().normalize_or((b - a).normalize_or(DVec3::Y));
        Self { a: l.a, b: l.b, arm_a: at - a, arm_b: at - b, dir, firm: area / a.distance(b).max(0.02), area }
    }
    fn bend(&self) -> f64 {
        self.firm * self.area / 12.0
    }
    pub fn stiffness(&self, arm: DVec3) -> [DMat3; 2] {
        let push = outer(self.dir) * (self.firm * (1.0 - SHEAR)) + DMat3::IDENTITY * (self.firm * SHEAR);
        let x = cross(arm);
        [push, x * push * x.transpose() + DMat3::IDENTITY * self.bend()]
    }
    pub fn answer(&self, x: &[Move]) -> (DVec3, DVec3) {
        let (a, b) = (&x[self.a as usize], &x[self.b as usize]);
        let gap = b[0] + b[1].cross(self.arm_b) - a[0] - a[1].cross(self.arm_a);
        let along = self.dir * gap.dot(self.dir);
        ((along + (gap - along) * SHEAR) * self.firm, (b[1] - a[1]) * self.bend())
    }
    pub fn stress(&self, x: &[Move]) -> Stress {
        let (force, turn) = self.answer(x);
        let (along, twist) = (force.dot(self.dir), turn.dot(self.dir));
        let edge = self.area.sqrt();
        let bend = 6.0 * (turn - self.dir * twist).length() / (self.area * edge);
        let (flat, side) = (along / self.area, (force - self.dir * along).length() / self.area);
        Stress {
            pull: (flat + bend).max(0.0) as f32,
            shear: (side + 4.8 * twist.abs() / (self.area * edge)) as f32,
            press: (bend - flat).max(0.0) as f32,
            squeeze: (-flat).max(0.0) as f32,
        }
    }
}
