//! Eine einzelne Aufnahme als Grundbewegung: sitzen, lehnen, aufstehen.
use super::round::Round;
use crate::anim::motion::{BoneClip, Drive, Playing, PoseSource, Report, SoleState};
use skald_asset::motion::{BonePose, Spot};

#[derive(Clone)]
pub struct Single {
    clip: BoneClip,
    looped: bool,
    t: f32,
    was: f32,
}
impl Single {
    pub fn new(clip: BoneClip, looped: bool) -> Self {
        Self { clip, looped, t: 0.0, was: 0.0 }
    }
}
impl PoseSource for Single {
    fn step(&mut self, d: &Drive) -> Spot {
        let (a, c) = (self.t, &self.clip);
        let b = if self.looped { a + d.dt } else { (a + d.dt).min(c.len()) };
        (self.was, self.t) = (a, if self.looped { b.rem_euclid(c.len()) } else { b });
        c.travel(a, b)
    }
    fn pose(&self, out: &mut BonePose) {
        self.clip.sample(self.t, out);
    }
    fn feet(&self) -> Option<[SoleState; 2]> {
        Some(self.clip.soles(self.t))
    }
    fn done(&self) -> bool {
        !self.looped && self.t >= self.clip.len()
    }
    fn phase(&self) -> Option<f32> {
        Some(Round::of(&self.clip).phase(self.t))
    }
    fn set_phase(&mut self, p: f32) {
        if self.looped {
            self.t = Round::of(&self.clip).time(p).rem_euclid(self.clip.len());
        }
    }
    fn playing(&self) -> Option<Playing<'_>> {
        Some(Playing { clip: &self.clip, from: self.was, to: self.t })
    }
    fn alone(&self) -> bool {
        true
    }
    fn report(&self) -> Report {
        Report { take: self.clip.take.name.clone(), t: self.t, ..Default::default() }
    }
}
/// Nichts Aufgenommenes: Die Figur steht in ihrer Grundhaltung
#[derive(Clone)]
pub struct Rest;
impl PoseSource for Rest {
    fn step(&mut self, _: &Drive) -> Spot {
        Spot::default()
    }
    fn pose(&self, _: &mut BonePose) {}
    fn resting(&self) -> bool {
        true
    }
}
