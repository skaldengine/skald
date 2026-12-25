mod air;
mod bake;
mod cover;
mod door;
mod far;
mod flaws;
mod keep;
mod nav;
mod places;
mod roam;
mod seek;
mod sense;
mod show;
mod tend;
mod walk;

pub use cover::{Cover, Guard, Hide};
pub use door::Door;
pub(crate) use keep::Mark;
pub use nav::{Nav, Net};
pub use places::{Doubt, Place};
pub use seek::{Found, Seek, Test};
pub use sense::{Heard, Noise, Profile, SenseDesc, Senses, Track, sight_clear};
pub use show::Show;
pub use walk::{Goal, Mover, Order, Phase, Walk};

use crate::world::World;

#[derive(Default)]
pub struct Ai {
    pub nav: Option<Box<Nav>>,
    pub walk: Walk,
    pub senses: Senses,
    pub show: Show,
    pub frame: u32,
}
impl World {
    pub(crate) fn walk_ai(&mut self) {
        let mut ai = std::mem::take(&mut self.ai);
        ai.frame += 1;
        if let Some(nav) = &mut ai.nav {
            nav.doors(self, ai.frame);
            ai.walk.step(nav, self, ai.frame);
        }
        self.ai = ai;
    }
    pub(crate) fn sense_ai(&mut self) {
        let mut ai = std::mem::take(&mut self.ai);
        ai.senses.step(ai.nav.as_deref_mut(), self, ai.frame);
        if let Some(nav) = &mut ai.nav {
            nav.tend(self, false);
        }
        self.ai = ai;
    }
    pub(crate) fn settle_nav(&mut self) {
        let mut ai = std::mem::take(&mut self.ai);
        if let Some(nav) = &mut ai.nav {
            nav.tend(self, true);
        }
        self.ai = ai;
    }
}
