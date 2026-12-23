//! Materialien, deren Fläche ein Shader des Spiels ausrechnet, siehe `own/`.
use super::{MaterialDesc, Resources};
use crate::{Decal, Instance, Shade, View};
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
    /// Was an den Shadern des Spiels kaputt ist und an den Materialien seitdem nicht mehr stimmt
    pub fn misfit(&self) -> Result<()> {
        let broken = self.own.shelf.sound().err().map(|e| e.to_string());
        let all: Vec<_> = broken.into_iter().chain(self.own.wrong.iter().cloned()).collect();
        ensure!(all.is_empty(), "{}", all.join("\n"));
        Ok(())
    }
    /// Alle Werte, die der Shader dieses Materials hat, auch die nicht genannten
    pub fn shade_of(&self, d: &MaterialDesc) -> Shade {
        let s = d.shader.as_deref().and_then(|s| self.own.shelf.find(s));
        s.map_or_else(|| d.values.clone(), |s| s.1.every(&d.values))
    }
    /// Klebt gerade etwas, das ein Shader des Spiels zeichnet?
    pub(crate) fn sticky(&self, v: &View, things: &[Instance]) -> bool {
        let own =
            |d: &Decal| self.material_ids.get(&*d.material).and_then(|i| self.own.of(*i)).is_some_and(|m| m.sticker);
        v.decals.iter().any(own) || things.iter().filter_map(|i| i.decals.as_ref()).any(|l| l.iter().any(own))
    }
    /// Zeichnet ein Shader des Spiels diesen Aufkleber? 2: ja, und ohne Textur, die ihm eine Form gäbe
    pub(crate) fn own_decal(&self, id: u32) -> u32 {
        let own = self.own.of(id).is_some_and(|m| m.sticker);
        if own { 1 + self.descs[id as usize].1.a.set.is_empty() as u32 } else { 0 }
    }
    /// Nummern und Namen aller Materialien
    pub(crate) fn numbered(&self) -> impl Iterator<Item = (u32, &String)> {
        self.descs.iter().enumerate().map(|(i, d)| (i as u32, &d.0))
    }
    pub(super) fn is_pierced(&self, d: &MaterialDesc) -> bool {
        // Ein Aufkleber hat keine Löcher, auch wenn sein Shader anderswo welche macht
        let own = d.shader.as_deref().filter(|_| d.decal.is_none()).and_then(|s| self.own.shelf.find(s));
        own.is_some_and(|s| s.1.does.holes)
    }
}
