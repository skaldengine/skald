//! Eine Welt, die bearbeitet wird: Es vergeht Zeit, aber nichts bewegt sich von selbst.
mod effects;
mod flat;
mod follow;
mod plan;
mod puppet;
mod redo;
mod retune;
mod scatter;
mod soil;
mod street;
mod yard;

pub use follow::{Follow, Followed};
pub use puppet::{Figure, Puppet};

use super::World;

impl World {
    /// Erstes Bild einer neuen Welt: Haltung einnehmen, Zeitverlauf verwerfen
    pub fn pose_and_cut(&mut self) {
        self.breathe(0.0);
        self.cut = true;
    }
    /// Eine Figur in eine Haltung stellen: den Augenblick `t` einer Animation. Gilt ab dem nächsten [`Self::breathe`]
    pub fn mime(&mut self, id: u32, clip: Option<(&str, f32)>) -> anyhow::Result<()> {
        let clip = clip.map(|(n, t)| Ok::<_, anyhow::Error>((self.clip(id, n)?, t))).transpose()?;
        if let Some(c) = self.get_mut(id).and_then(|e| e.char.as_mut()) {
            c.anim.show(clip);
        }
        Ok(())
    }
    /// Ein Bild für den Editor. Wind, Wolken und Wasser laufen weiter, Figuren und lose Teile bleiben stehen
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
