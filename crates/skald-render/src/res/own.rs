//! Materialien, deren Fläche ein Shader des Spiels ausrechnet, siehe `own/`.
use super::{MaterialDesc, Resources};
use crate::Shade;
use anyhow::{Result, ensure};

/// Schalter im Material: hat einen eigenen Shader, und der macht Löcher
pub(super) const OWN: u32 = 1 << 30;
pub(super) const PIERCED: u32 = 1 << 29;

impl Resources {
    /// Andere Shader des Spiels für dieselben Materialien. Sie gelten, so weit sie passen, siehe [`Self::misfit`]
    pub(crate) fn set_shaders(&mut self, shelf: crate::Shelf) {
        self.own.renew(shelf, &self.descs);
        for i in 0..self.descs.len() {
            let holes = self.own.of(i as u32).is_some_and(|m| m.holes);
            self.materials[i].flags = self.materials[i].flags & !PIERCED | if holes { PIERCED } else { 0 };
        }
        self.new_materials = true;
        self.looks += 1;
        // Felder merken sich Schalter ihrer Netze
        self.moves += 1;
    }
    /// Was an den Materialien seit den letzten Shadern nicht mehr stimmt
    pub fn misfit(&self) -> Result<()> {
        ensure!(self.own.wrong.is_empty(), "{}", self.own.wrong.join("\n"));
        Ok(())
    }
    /// Alle Werte, die der Shader dieses Materials hat, auch die nicht genannten
    pub fn shade_of(&self, d: &MaterialDesc) -> Shade {
        let s = d.shader.as_deref().and_then(|s| self.own.shelf.find(s));
        s.map_or_else(|| d.values.clone(), |s| s.1.every(&d.values))
    }
    /// Nummern und Namen aller Materialien
    pub(crate) fn numbered(&self) -> impl Iterator<Item = (u32, &String)> {
        self.descs.iter().enumerate().map(|(i, d)| (i as u32, &d.0))
    }
    pub(super) fn is_pierced(&self, d: &MaterialDesc) -> bool {
        d.shader.as_deref().and_then(|s| self.own.shelf.find(s)).is_some_and(|s| s.1.does.holes)
    }
}
