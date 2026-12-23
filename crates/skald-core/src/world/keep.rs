//! Alles Stoffliche der Welt merken und zurückholen: Körper, Trümmer, Gelenke, Tuch, Getragenes.
use super::{Cloths, World, Wrecks, Yard};
use crate::phys::Kept;

/// Stand in einem Augenblick. Figuren und Dinge selbst stehen nicht darin, sie gehören dem, der die Welt merkt
pub struct Matter {
    phys: Kept,
    yard: Yard,
    wrecks: Wrecks,
    cloths: Cloths,
}
impl World {
    pub fn keep_matter(&self) -> Matter {
        let (yard, wrecks, cloths) = (self.yard.clone(), self.wrecks.clone(), self.cloths.clone());
        Matter { phys: self.phys.keep(), yard, wrecks, cloths }
    }
    /// Zurück zu einem gemerkten Stand, der sich danach noch einmal holen lässt
    pub fn back_matter(&mut self, m: &Matter) {
        self.phys.back(&m.phys);
        (self.yard, self.wrecks, self.cloths) = (m.yard.clone(), m.wrecks.clone(), m.cloths.clone());
    }
}
