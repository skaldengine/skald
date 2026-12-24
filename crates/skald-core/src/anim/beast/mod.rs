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
mod paddle;
mod plan;
mod pose;
mod solve;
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
    /// So weit reckt es den Hals aus dem Wasser, Grad
    crane: f32,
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
    /// Liegt im Wasser und rudert
    swims: bool,
    /// Wird von seinen Flügeln getragen
    flies: bool,
    wings: Wings,
}
/// Was ein Reiter von seinem Tier spürt
#[derive(Clone, Copy, Debug, Default)]
pub struct Tact {
    /// Trab und Galopp 0..1 und die Stelle im Takt
    pub trot: f32,
    pub gallop: f32,
    pub phase: f32,
    /// Beschleunigung nach vorn, m/s²
    pub pull: f32,
    /// Drehung, Grad je Sekunde, links positiv
    pub spin: f32,
    /// Steigen im Sprung und im Flug, m/s
    pub rise: f32,
    /// In der Luft, ohne zu fliegen
    pub leaps: bool,
    pub swims: bool,
    pub flies: bool,
}

impl Beast {
    /// Gangart für Skripte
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
    /// Galoppiert es auf der linken Hand?
    pub fn left_lead(&self) -> bool {
        self.beat.left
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
