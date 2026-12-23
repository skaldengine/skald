//! Eine Welt, die bearbeitet wird: Es vergeht Zeit, aber nichts bewegt sich von selbst.
mod follow;
mod plan;

pub use follow::{Follow, Followed};

use super::World;

impl World {
    /// Erstes Bild einer neuen Welt: Haltung einnehmen, Zeitverlauf verwerfen
    pub fn pose_and_cut(&mut self) {
        self.breathe(0.0);
        self.cut = true;
    }
    /// Ein Bild für den Editor. Wind, Wolken und Wasser laufen weiter, Figuren und lose Teile bleiben stehen
    pub fn breathe(&mut self, dt: f32) {
        self.dt = dt;
        self.time += dt;
        self.cut = false;
        self.hold_still();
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
