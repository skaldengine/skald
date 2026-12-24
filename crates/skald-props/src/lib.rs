//! Vorrat an Modellen aus Rechenregeln: Kisten, Zäune, Bögen, Bäume, Hütten, ohne Vorlagen, ohne Lizenzen.
//! `skald model new box --like crate` schreibt eins davon als gewöhnliches Modell mit Prefab ins Spiel: mit
//! Festkörpern, Licht und Leiter, und mit Materialien, die `skald-matter` malt. Jede Regel nimmt nur ein [`Want`]:
//! gleicher Wunsch, gleiches Ding, auf jedem Rechner.
//!
//! `stock` ist die Liste, `kinds` baut, `kit`, `form` und `cut` sind das Werkzeug dafür, `mats` die Materialien,
//! `scene` schreibt das Prefab.
mod cut;
mod form;
mod kinds;
mod kit;
pub mod mats;
mod scene;
mod stock;
#[cfg(test)]
mod tests;

pub use kit::{Part, Solid};
pub use stock::{ALL, Prop, find};

use anyhow::{Result, ensure};
use glam::Vec3;

/// Was der Besteller wünscht
#[derive(Clone, Copy, Debug)]
pub struct Want {
    pub seed: u32,
    /// Abnutzung: 0 = neu, 1 = am Ende
    pub wear: f32,
    /// Breit, hoch, tief in Metern. Ohne Angabe das übliche Maß
    pub size: Option<Vec3>,
}
impl Default for Want {
    fn default() -> Self {
        Self { seed: 1, wear: 0.4, size: None }
    }
}
/// Fertig gebaut: das erste Teil steht am Ursprung, weitere sind für sich beweglich
pub struct Thing {
    pub parts: Vec<Part>,
    /// Gewicht in Kilogramm, 0 = steht immer fest
    pub kg: f32,
}
/// Größer sähen die Dinge falsch aus, die Kiste würde zum Haus. Wie klein eins sein darf, steht in der Liste
pub const MOST: f32 = 4.0;

impl Prop {
    pub fn make(&self, w: &Want) -> Result<Thing> {
        let usual = Vec3::from(self.size);
        let size = w.size.unwrap_or(usual);
        ensure!((0.0..=1.0).contains(&w.wear), "The wear must be between 0 and 1, it is {}", w.wear);
        for (k, side) in ["wide", "high", "deep"].into_iter().enumerate() {
            let (lo, hi) = (usual[k] * self.least, usual[k] * MOST);
            ensure!(
                (lo..=hi).contains(&size[k]),
                "'{}' can be {lo:.2} to {hi:.2} m {side}, not {}. Take a size in between, or give the entity a scale",
                self.name,
                size[k]
            );
        }
        let mut k = kit::Kit::new(size, w.seed, w.wear);
        (self.make)(&mut k);
        let grown = (size / usual).element_product();
        Ok(Thing { parts: k.parts, kg: (self.kg * grown * 10.0).round() / 10.0 })
    }
}
impl Thing {
    /// Untere und obere Ecke von allem zusammen
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let all = self.parts.iter().flat_map(|p| p.mesh.vertices.iter().map(move |v| Vec3::from(v.pos) + p.at));
        all.fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)))
    }
    pub fn triangles(&self) -> usize {
        self.parts.iter().map(|p| p.mesh.tri_material.len()).sum()
    }
    /// Eigene Materialien statt der gemeinsamen: aus `timber` wird `<group>_timber`. Das Prefab vorher schreiben, es
    /// sucht den Klang unter den alten Namen
    pub fn regroup(&mut self, group: &str) {
        let all = self.parts.iter_mut().flat_map(|p| &mut p.mesh.materials);
        all.for_each(|m| *m = format!("{group}_{m}"));
    }
    /// Namen aller Materialien, jeder einmal
    pub fn materials(&self) -> Vec<&str> {
        let mut v: Vec<&str> = self.parts.iter().flat_map(|p| p.mesh.materials.iter().map(String::as_str)).collect();
        v.sort_unstable();
        v.dedup();
        v
    }
}
