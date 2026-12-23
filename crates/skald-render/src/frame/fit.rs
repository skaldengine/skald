//! Was die Schritte zwischen zwei Bildern brauchen: Platz schaffen und mit der Welt umziehen.
use super::Passes;
use crate::{Look, Quality, View};
use anyhow::Result;
use glam::{Vec2, Vec3};
use skald_gpu::Gpu;
use std::sync::Arc;

/// Wofür [`Passes::fit`] Platz schaffen soll
pub struct Wish {
    pub quality: Quality,
    pub look: Look,
    pub out: [u32; 2],
}

impl Passes {
    /// Platz für das, was Stufe und Geschmack verlangen. `live`: Er darf ein paar Bilder später kommen
    pub fn fit(&mut self, gpu: &Arc<Gpu>, v: &View, r: &Wish, n: u64, live: bool) -> Result<()> {
        self.fog.fit(gpu, r.quality.fog, n, live)?;
        self.post.fit(gpu, v, r, live)
    }
    /// Für `probe.rs`
    pub fn visible(&self) -> &skald_gpu::Buffer {
        self.geometry.clusters()
    }
    /// Spuren im Schnee und der Vergleich der Lampen ziehen mit um, siehe [`Renderer::shift`]
    pub fn shift(&mut self, by: Vec3) {
        self.tracks.center += Vec2::new(by.x, by.z);
        self.water.shift(Vec2::new(by.x, by.z));
        self.glass.shift();
        self.weather.shift(Vec2::new(by.x, by.z));
        self.effects.shift(by);
        self.contact.shift();
        self.lighting.lamps.shift(by);
    }
}
