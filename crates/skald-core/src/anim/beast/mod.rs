mod desc;
mod feet;
mod find;
mod gait;
mod head;
mod limbs;
mod paddle;
mod plan;
mod pose;
mod solve;
mod stand;
mod strand;
#[cfg(test)]
pub(super) mod tests;
mod trunk;
mod wings;

pub use desc::{BeastDesc, SeatDesc};
pub use find::Tree;
pub use plan::Plan;
pub use pose::{BeastPose, parse};

use super::{animator::Animator, cloth::SheetSim};
use feet::Foot;
use gait::Beat;
use glam::Vec3;
use trunk::Motion;
use wings::Wings;

#[derive(Clone, Default)]
pub struct Beast {
    feet: Vec<Foot>,
    beat: Beat,
    motion: Motion,
    sims: Vec<SheetSim>,
    ankle: Vec<f32>,
    look: Vec3,
    bob: f32,
    crane: f32,
    ears: f32,
    breath: f32,
    effort: f32,
    time: f32,
    speed: f32,
    nr: f32,
    fresh: bool,
    air: bool,
    swims: bool,
    flies: bool,
    wings: Wings,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Tact {
    pub trot: f32,
    pub gallop: f32,
    pub phase: f32,
    pub pull: f32,
    pub spin: f32,
    pub rise: f32,
    pub leaps: bool,
    pub swims: bool,
    pub flies: bool,
}

impl Beast {
    pub fn pace(&self) -> &'static str {
        if self.flies {
            "fly"
        } else if self.air {
            "air"
        } else if self.swims {
            "swim"
        } else if self.beat.goes {
            self.beat.pace.name()
        } else {
            "stand"
        }
    }
    pub fn tact(&self) -> Tact {
        let b = &self.beat;
        let runs = b.goes && !self.air && !self.swims;
        let trot = (b.pace == gait::Pace::Trot) as u32 as f32 * (1.0 - b.bound);
        let (trot, gallop) = if runs { (trot, b.bound * (0.35 + 0.65 * b.run)) } else { (0.0, 0.0) };
        Tact {
            trot,
            gallop,
            phase: b.phase,
            pull: self.motion.pull,
            spin: self.motion.spin,
            rise: if self.air { self.motion.rise } else { 0.0 },
            leaps: self.air && !self.flies,
            swims: self.swims,
            flies: self.flies,
        }
    }
    pub fn left_lead(&self) -> bool {
        self.beat.left
    }
    pub fn phase(&self) -> f32 {
        self.beat.phase
    }
    pub(super) fn speed(&self) -> f32 {
        self.speed
    }
    pub(super) fn gaze(&self) -> Vec3 {
        self.look
    }
    pub(super) fn let_feet_go(&mut self) {
        self.feet.iter_mut().for_each(|x| x.posed = true);
    }
    pub fn flinch(&mut self, dir: Vec3) {
        self.motion.hit(dir);
    }
    pub fn shift(&mut self, by: Vec3) {
        self.motion.shift(by);
        for x in &mut self.feet {
            x.at += by;
            x.level += by.y;
            if let Some(a) = &mut x.air {
                a.carry(&|p| p + by);
            }
        }
        for s in &mut self.sims {
            s.at.1 += by;
            s.p.iter_mut().chain(&mut s.old).for_each(|p| *p += by);
        }
    }
    pub fn ride(&mut self, carry: &dyn Fn(Vec3) -> Vec3, turn: f32) {
        for x in &mut self.feet {
            let to = carry(x.at);
            x.level += to.y - x.at.y;
            (x.at, x.yaw) = (to, x.yaw + turn);
            if let Some(a) = &mut x.air {
                a.carry(carry);
            }
        }
        self.motion.ride(turn, carry(self.motion.pos));
    }
}
impl Animator {
    pub fn soles(&self, scale: f32) -> Vec<(Vec3, bool)> {
        let Some(p) = &self.rig.beast else { return vec![] };
        let b = &self.beast;
        let one = |(k, x): (usize, &Foot)| {
            let (q, at) = self.global[p.legs[k].foot];
            (
                at + q * (limbs::tip(p, scale) - Vec3::Y * (b.ankle[k] * scale)),
                x.air.is_none() && x.short < 0.002 && !x.posed && !b.air,
            )
        };
        b.feet.iter().enumerate().map(one).collect()
    }
}
