mod apply;
mod ask;
mod beam;
mod check;
mod clips;
mod cord;
mod ctx;
mod foot;
mod hang;
mod holds;
mod jump;
mod ledge;
mod limb;
mod mode;
mod pick;
mod plan;
#[cfg(test)]
mod probe;
mod pull;
mod rope;
mod run;
mod rungs;
mod scale;
mod seed;
mod squeeze;
mod swim;
#[cfg(test)]
mod tests;
mod wall;
mod way;

pub use apply::Marks;
pub(crate) use apply::{afar, pivot};
pub use ask::{Ask, Free, Opts};
pub use check::Report;
pub use clips::find as pose;
pub use cord::Cord;
pub use ctx::{Ctx, Me};
pub use ledge::Lip;
pub use mode::{Go, Mode};
pub(crate) use seed::Seed;
pub use skald_scene::{LadderDesc, RopeDesc};

use crate::{
    anim::{Acts, Clip, ClipSet, Hold},
    phys::Moved,
};
use glam::{Quat, Vec3};
use limb::Limbs;
use std::sync::Arc;

#[derive(Clone, Copy, Debug)]
pub struct Told {
    pub what: &'static str,
    pub value: f32,
    pub speed: f32,
}
#[derive(Clone)]
pub struct Travel {
    pub opts: Opts,
    pub ask: Ask,
    pub mode: Mode,
    limbs: Limbs,
    pub narrow: f32,
    flight: Option<Vec3>,
    top: Option<f32>,
    speed_down: f32,
    cool: f32,
    push: f32,
    told: Vec<Told>,
    clips: Arc<ClipSet>,
    choice: pick::Choice,
    clip: String,
    out: Vec3,
    seen: [Option<Vec3>; 9],
    free: [bool; 9],
    held: f32,
    fresh: bool,
    pub(crate) strides: bool,
    pub(crate) heard: bool,
    body: Quat,
    pub(crate) owed: Option<Moved>,
    pub leaps: u32,
}
pub struct Frame {
    pub hold: Option<Hold>,
    pub clip: &'static str,
    pub take: Option<(Arc<Clip>, f32)>,
    pub pace: f32,
    pub afloat: f32,
    pub placed: bool,
    pub launch: Option<Vec3>,
    pub pull: Option<(u32, cord::Load)>,
    pub cut: bool,
}

impl Travel {
    pub fn new(opts: Opts, clips: Arc<ClipSet>, acts: Arc<Acts>) -> Self {
        Self {
            opts,
            ask: Ask::default(),
            mode: Mode::Foot,
            limbs: Limbs::default(),
            narrow: 0.0,
            flight: None,
            top: None,
            speed_down: 0.0,
            cool: 0.0,
            push: 0.0,
            told: vec![],
            clips,
            choice: pick::Choice::new(acts),
            clip: String::new(),
            out: Vec3::Z,
            seen: [None; 9],
            free: [false; 9],
            held: 0.0,
            fresh: false,
            strides: false,
            heard: false,
            body: Quat::IDENTITY,
            owed: None,
            leaps: 0,
        }
    }
    pub fn attached(&self) -> bool {
        !matches!(self.mode, Mode::Foot)
    }
    pub fn afloat(&self) -> bool {
        matches!(self.mode, Mode::Swim(_))
    }
    pub fn rope(&self) -> Option<u32> {
        if let Mode::Rope(r) = &self.mode { Some(r.id) } else { None }
    }
    pub fn release(&mut self) -> bool {
        let on = self.attached();
        if on {
            (self.mode, self.cool, self.push) = (Mode::Foot, 0.4, 0.0);
            self.bare();
            self.tell("foot", 0.0, 0.0);
        }
        on
    }
    pub fn moved_away(&mut self) {
        (self.flight, self.top, self.speed_down) = (None, None, 0.0);
    }
    pub fn shift(&mut self, by: Vec3) {
        self.release();
        self.top = self.top.map(|y| y + by.y);
    }
    fn bare(&mut self) {
        self.limbs = Limbs::default();
        (self.seen, self.free, self.held) = ([None; 9], [false; 9], 0.0);
    }
    pub fn take(&mut self, go: Go) {
        self.follow(go);
        self.tell(self.mode.name(), 0.0, 0.0);
    }
    fn tell(&mut self, what: &'static str, value: f32, speed: f32) {
        self.leaps += u32::from(matches!(what, "leap" | "jump"));
        self.told.push(Told { what, value, speed });
    }
}
