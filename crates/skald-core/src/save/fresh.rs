//! Ein neues Spiel
use crate::world::World;

/// Was die Engine und ihre Bausteine über Szenen aufschreiben. Zu einem neuen Spiel gehört nichts davon
const PAST: [&str; 11] =
    ["_world", "_doors", "_felled", "_dug", "_tracks", "_sim", "_sim_kept", "_here", "_parts", "_minds", "_wanted"];

impl World {
    /// Gleich beginnt es: nichts von dem, was in irgendeiner Szene oder Zone geschah, gilt noch
    pub(crate) fn forget_all(&mut self) {
        self.memory.fresh = true;
        self.forget_past();
    }
    /// Noch einmal beim Verlassen: Bis dahin schreiben Zonen und Bausteine weiter auf
    pub(super) fn forget_past(&mut self) {
        PAST.iter().for_each(|k| drop(self.store.remove(*k)));
        self.memory.told = false;
        self.store_dirty = true;
    }
}
