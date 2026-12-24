//! Ein neues Spiel
use super::Remember;
use crate::world::World;

impl World {
    /// Gleich beginnt es: nichts von dem, was in irgendeiner Szene oder Zone geschah, gilt noch
    pub(crate) fn forget_all(&mut self) {
        // Beim Verlassen käme es sonst wieder dazu
        self.scene.remember = Some(false);
        self.memory.remember = Remember::None;
        for what in ["_world", "_doors", "_felled", "_dug", "_tracks", "_sim", "_here"] {
            self.store.remove(what);
        }
        self.store_dirty = true;
    }
}
