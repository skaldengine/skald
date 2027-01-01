mod effects;
mod env;
mod flat;
mod follow;
mod plan;
mod puppet;
mod redo;
mod retune;
mod scatter;
mod soil;
mod street;
mod things;
mod yard;

pub use follow::{Follow, Followed};
pub use puppet::{Figure, Puppet};
pub use things::Former;
pub(crate) use things::{SKY, WET};

use super::World;

impl World {
    pub fn pose_and_cut(&mut self) {
        self.breathe(0.0);
        self.cut = true;
    }
    pub fn mime(&mut self, id: u32, clip: Option<(&str, f32)>) -> anyhow::Result<()> {
        let clip = clip.map(|(n, t)| Ok::<_, anyhow::Error>((self.clip(id, n)?, t))).transpose()?;
        if let Some(c) = self.get_mut(id).and_then(|e| e.char.as_mut()) {
            c.anim.show(clip);
        }
        Ok(())
    }
    pub fn breathe(&mut self, dt: f32) {
        self.dt = dt;
        self.time += dt as f64;
        self.cut = false;
        self.waft(dt);
        self.hold_still();
        self.settle();
        self.stamps.clear();
        self.drops.clear();
        self.events.clear();
        self.audio.clear();
        self.ui.items.clear();
        self.rest_colliders();
        self.entities.begin();
    }
}
