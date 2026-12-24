//! Tiere: Körper mit zwei, vier, sechs oder acht Beinen. Der Gang entsteht aus dem Tempo, Füße bleiben stehen, wo sie
//! aufsetzen, der Rumpf richtet sich nach ihnen. Animationen legen sich darüber.
//!
//! Reihenfolge eines Bildes: Takt (`gait`), Füße (`feet`), Rumpf (`trunk`), Beine (`limbs`), Hals und Kopf (`head`),
//! Schwanz und Haare (`strand`). `plan` und `find` lesen das Skelett.
mod desc;
mod feet;
mod find;
mod gait;
mod head;
mod limbs;
mod plan;
mod pose;
mod solve;
mod strand;
#[cfg(test)]
pub(super) mod tests;
mod trunk;

pub use desc::{BeastDesc, SeatDesc};
pub use find::Tree;
pub use plan::Plan;
pub use pose::{BeastPose, parse};

use super::{animator::Animator, cloth::SheetSim};
use feet::Foot;
use gait::Beat;
use glam::Vec3;
use trunk::Motion;

/// Bewegungszustand eines Tiers
#[derive(Clone, Default)]
pub struct Beast {
    feet: Vec<Foot>,
    beat: Beat,
    motion: Motion,
    sims: Vec<SheetSim>,
    /// Höhe des Fußgelenks in Ruhe, je Bein
    ankle: Vec<f32>,
    look: Vec3,
    bob: f32,
    ears: f32,
    /// Atem: Takt und Anstrengung 0..1
    breath: f32,
    effort: f32,
    time: f32,
    /// m/s bei Größe 1, auch beim Drehen auf der Stelle
    speed: f32,
    /// Eigene Zahl, damit ein Rudel nicht im Takt atmet und zuckt
    nr: f32,
    fresh: bool,
    air: bool,
}

impl Beast {
    /// Gangart für Skripte
    pub fn pace(&self) -> &'static str {
        if self.air {
            "air"
        } else if self.beat.goes {
            self.beat.pace.name()
        } else {
            "stand"
        }
    }
    /// Trab und Galopp 0..1 und die Stelle im Takt, für den Reiter
    pub fn rhythm(&self) -> (f32, f32, f32) {
        let gallop = self.beat.bound * (0.35 + 0.65 * self.beat.run);
        let trot = (self.beat.pace == gait::Pace::Trot && self.beat.goes) as u32 as f32 * (1.0 - self.beat.bound);
        (trot, if self.beat.goes { gallop } else { 0.0 }, self.beat.phase)
    }
    /// 0..1: Stelle im Takt, 0 = hinten links setzt auf
    pub fn phase(&self) -> f32 {
        self.beat.phase
    }
    pub(super) fn speed(&self) -> f32 {
        self.speed
    }
    /// Wohin es blickt, Grad vom Rumpf aus
    pub(super) fn gaze(&self) -> Vec3 {
        self.look
    }
    /// Eine Aufnahme führt die Beine: Kein Fuß steht mehr sicher auf seiner Stelle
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
    /// Eine Plattform trägt das Tier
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
    /// Alle Füße: wo die Zehenspitze nach allen Gelenken wirklich ist, und ob der Fuß gerade steht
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
