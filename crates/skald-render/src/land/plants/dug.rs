//! Wo jemand gräbt oder aufschüttet, verschwindet das Gras. Größere Pflanzen haben Nummern, die nennt das Spiel selbst.
use super::Plants;
use glam::Vec2;
use skald_land::{
    Dug,
    dig::{Area, BARE},
};
use std::sync::Arc;

/// So weit darf sich der Boden heben und senken, bis ein Halm sichtbar schwebt oder versinkt, in Metern
const SHIFT: f32 = 0.05;

impl Plants {
    pub(in crate::land) fn dig(&mut self, dug: Option<&Arc<Dug>>, areas: &[Area]) {
        self.dug = dug.cloned();
        let mut soil = self.soil.lock().unwrap();
        for k in self.have.keys().filter(|k| k.ring == 0 && areas.iter().any(|a| k.meets(a.0, a.1))) {
            self.weed(&mut soil, *k);
        }
    }
    /// Ist der Boden hier noch, wie er war?
    pub(super) fn whole(&self, p: [f32; 3]) -> bool {
        let p = Vec2::new(p[0], p[2]);
        self.dug.as_ref().is_none_or(|d| d.at(p).abs() < SHIFT && d.bare(p) < BARE)
    }
}
