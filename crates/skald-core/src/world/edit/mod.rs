//! Eine Welt, die bearbeitet wird: Es vergeht Zeit, aber nichts bewegt sich von selbst.
mod follow;
mod plan;

pub use follow::{Follow, Followed};

use super::World;

impl World {
    /// Ein Bild für den Editor. Wind, Wolken und Wasser laufen weiter, Figuren und lose Teile bleiben stehen
    pub fn breathe(&mut self, dt: f32) {
        self.dt = dt;
        self.time += dt;
        self.cut = false;
        self.stamps.clear();
        self.drops.clear();
        self.events.clear();
        self.audio.clear();
        self.ui.items.clear();
        for e in &mut self.entities {
            e.prev = e.xform();
        }
    }
}
