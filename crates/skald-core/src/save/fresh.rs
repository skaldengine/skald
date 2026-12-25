use crate::world::World;

const PAST: [&str; 11] =
    ["_world", "_doors", "_felled", "_dug", "_tracks", "_sim", "_sim_kept", "_here", "_parts", "_minds", "_wanted"];

impl World {
    pub(crate) fn forget_all(&mut self) {
        self.memory.fresh = true;
        self.forget_past();
    }
    pub(super) fn forget_past(&mut self) {
        PAST.iter().for_each(|k| drop(self.store.remove(*k)));
        self.memory.told = false;
        self.store_dirty = true;
    }
}
