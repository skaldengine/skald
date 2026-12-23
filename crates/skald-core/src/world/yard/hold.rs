//! Lose Dinge tragen: Sie folgen einer Hand oder einem Punkt vor der Figur, so stark, wie sie heben kann.
use super::{Stir, join::end_in};
use crate::{
    phys::End,
    world::{Event, World},
};
use anyhow::{Result, ensure};
use glam::{Quat, Vec3};

#[derive(Clone)]
pub struct Hold {
    pub who: u32,
    pub item: u32,
    /// Knochen, ohne ihn ein Punkt in den Achsen der Figur
    pub bone: Option<usize>,
    pub at: Vec3,
    pub turn: Quat,
    /// N
    pub force: f32,
    /// So lange ist es schon zu weit weg
    pub lost: f32,
}

impl World {
    pub fn grab(&mut self, who: u32, item: u32, bone: Option<usize>, at: Vec3, force: f32) -> Result<()> {
        ensure!(who != item, "a character cannot carry itself");
        ensure!(
            self.phys.motion(item).is_some(),
            "only loose things can be carried: give the entity a collider and a mass"
        );
        self.release(item, None);
        let hand = self.hand(who, bone, at).1;
        let turn = self.get(item).map_or(Quat::IDENTITY, |i| hand.inverse() * i.rot);
        self.phys.held(item, true);
        self.yard.holds.push(Hold { who, item, bone, at, turn, force, lost: 0.0 });
        Ok(())
    }
    /// Loslassen, mit `vel` werfen
    pub fn release(&mut self, item: u32, vel: Option<Vec3>) -> bool {
        let n = self.yard.holds.len();
        self.yard.holds.retain(|h| h.item != item);
        if n == self.yard.holds.len() {
            return false;
        }
        self.phys.held(item, false);
        if let (Some(v), Some(m)) = (vel, self.phys.motion(item)) {
            self.phys.impulse(item, v - m.0, Vec3::ZERO);
        }
        true
    }
    pub fn held_by(&self, who: u32) -> Option<u32> {
        self.yard.holds.iter().find(|h| h.who == who).map(|h| h.item)
    }
    /// Wohin die Hand ein Ding hält
    fn hand(&self, who: u32, bone: Option<usize>, at: Vec3) -> (Vec3, Quat) {
        let (p, q) = end_in(&self.entities, End { id: who, bone }).unwrap_or_default();
        let s = self.get(who).map_or(1.0, |e| e.scale.x);
        (p + q * at * s, q)
    }
    pub(super) fn draw_holds(&mut self) {
        let mut keep = vec![];
        for mut h in std::mem::take(&mut self.yard.holds) {
            let (p, q) = self.hand(h.who, h.bone, h.at);
            let there = self.get(h.who).is_some() && self.get(h.item).is_some();
            let far = if there { self.phys.carry(h.item, p, q * h.turn, h.force, self.dt.max(1e-3)) } else { f32::MAX };
            h.lost = if far > 0.8 { h.lost + self.dt } else { 0.0 };
            // Hängt es irgendwo fest, rutscht es aus der Hand
            if far < 3.0 && h.lost < 0.6 {
                keep.push(h);
            } else {
                self.phys.held(h.item, false);
                self.events.push(Event::Stir(Stir::Drop { who: h.who, item: h.item }));
            }
        }
        self.yard.holds = keep;
    }
}
