//! Die 2D-Seite der Welt: Leinwand, Ebenen, Bilder und Kamera. Dinge sind dieselben wie in 3D, nur mit einem Bild statt
//! eines Modells: Skripte, Ereignisse, Spielstände, Bots und Oberfläche wissen nichts davon.
mod again;
mod ahead;
mod bodies;
mod cam;
mod card;
mod chain;
mod keep;
mod light;
mod meet;
mod mirror;
mod paint;
mod puppet;
mod rest;
mod shelf;
mod shock;
mod sparks;
mod sprite;
mod stage;
mod tiles;
mod view;
mod water;

pub use bodies::{Body2, angle};
pub use cam::Eye2;
pub use keep::Kept;
pub use shelf::{Drawn, Laid, Shelf};
pub use shock::Shock;
pub use sprite::Sprite;
pub(crate) use stage::Guest;
pub use stage::{Placed, Stage};

use crate::{assets::Assets, scene::EntityDesc, world::World};
use anyhow::{Context, Result, ensure};
use skald_scene::{
    FlatDesc,
    flat2d::{Blend, Pool, Space, SpriteDesc},
};
use std::sync::Arc;

/// Was eine 2D-Szene außer ihren Dingen hat
pub struct Plane {
    /// Wie in der Szene, von Skripten verändert
    pub desc: FlatDesc,
    pub eye: Eye2,
    /// Die weiteren Bilder eines geteilten Bildschirms
    pub others: Vec<Eye2>,
    pub shelf: Arc<Shelf>,
    /// Karten und alles Feste
    pub stage: Stage,
    /// Lose Körper und Gelenke
    pub space: Space,
    pub pools: Vec<Pool>,
    /// Druckwellen im Bild, nur zum Ansehen
    pub shocks: Vec<Shock>,
}
impl Plane {
    pub fn new(a: &Assets, d: &FlatDesc) -> Self {
        Self {
            desc: d.clone(),
            eye: Eye2::new(&d.canvas),
            others: vec![],
            shelf: a.shelf.clone(),
            stage: Stage::default(),
            space: Space::new(d.canvas.gravity),
            pools: d.pools.iter().map(Pool::new).collect(),
            shocks: vec![],
        }
    }
    /// Kamera eines Bildes, ab 0
    pub fn eye_of(&self, k: usize) -> Option<&Eye2> {
        if k == 0 { Some(&self.eye) } else { self.others.get(k - 1) }
    }
}

impl World {
    pub fn is_flat(&self) -> bool {
        self.flat.is_some()
    }
    /// Punkte je Meter für Bilder, die selbst nichts dazu sagen
    pub fn texels2(&self) -> f32 {
        self.flat.as_ref().map_or(16.0, |p| p.desc.canvas.texels)
    }
    /// Einem neuen oder geänderten Ding geben, was seine Beschreibung für 2D verlangt
    pub(crate) fn dress2(&mut self, id: u32, d: &EntityDesc) -> Result<()> {
        let sprite = match &d.sprite {
            None => None,
            Some(s) => Some(self.picture(s)?),
        };
        ensure!(
            self.flat.is_none() || (d.model.is_empty() && d.character.is_none()),
            "model and character are 3D, use sprite in a flat scene"
        );
        self.hang2(id, sprite);
        d.body.as_ref().map_or(Ok(()), |b| self.embody2(id, b))
    }
    /// Dasselbe für ein Ding, das schon steht. Ein Körper, der gleich bleibt, behält Tempo und Gelenke
    pub(crate) fn redress2(&mut self, id: u32, d: &EntityDesc, resized: bool) -> Result<()> {
        let old = self.get(id).and_then(|e| e.body2.as_ref()).map(|b| &b.desc);
        if old == d.body.as_ref() && !resized {
            return self.dress2(id, &EntityDesc { body: None, ..d.clone() });
        }
        if let Some(e) = self.get_mut(id) {
            e.body2 = None;
        }
        if let Some(p) = &mut self.flat {
            p.space.remove(id);
        }
        self.dress2(id, d)
    }
    /// Anderes Bild an einem Ding, das es schon gibt
    pub fn set_sprite(&mut self, id: u32, d: &SpriteDesc) -> Result<()> {
        let s = self.picture(d)?;
        self.hang2(id, Some(s));
        Ok(())
    }
    fn picture(&self, s: &SpriteDesc) -> Result<Box<Sprite>> {
        s.check()?;
        let Some(p) = &self.flat else {
            // In 3D eine Tafel, siehe `card.rs`
            let only_2d = [
                (!s.effect.is_empty(), "effect"),
                (!s.layer.is_empty(), "layer"),
                (s.outline.is_some(), "outline"),
                (s.order != 0.0, "order"),
            ];
            for (is, key) in only_2d {
                ensure!(!is, "sprite.{key} only works in a 2D scene, one with a [canvas]");
            }
            ensure!(s.blend != Blend::Multiply, "sprite.blend = \"multiply\" only works in a 2D scene");
            return Ok(Box::new(Sprite::new(s, self.shelf.get(&s.image)?, 0)?));
        };
        p.shelf.check_effect(&s.effect)?;
        Ok(Box::new(Sprite::new(s, p.shelf.get(&s.image)?, p.desc.layer(&s.layer)?)?))
    }
    fn hang2(&mut self, id: u32, sprite: Option<Box<Sprite>>) {
        if let Some(e) = self.get_mut(id) {
            // Dasselbe Bild läuft weiter, wo es war
            let old = e.sprite.take();
            e.sprite = sprite.map(|mut s| {
                if let Some(o) = old.filter(|o| Arc::ptr_eq(&o.drawn, &s.drawn) && o.desc.clip == s.desc.clip) {
                    (s.play, s.rig) = (o.play, o.rig);
                }
                s
            });
        }
    }
    /// Ein Bild Spielzeit für alles, was nur es in 2D gibt
    pub(crate) fn step_flat(&mut self) {
        if self.flat.is_none() {
            return;
        }
        // Was an anderem hängt, muss schon dort sein, wo ein Skript dieses hingestellt hat
        self.carry();
        self.step_bodies();
        self.carry();
        self.play_sprites();
        self.move_eye();
        self.step_shocks();
    }
    /// Alle Bilder, die diese Szene nennt, jetzt lesen: Beim ersten Auftritt ruckelt sonst das Spiel
    pub(crate) fn fetch_sprites(&self) -> Result<()> {
        let all = self.scene.descs().filter_map(|e| Some((e.sprite.as_ref()?, e.origin.as_ref())));
        for (s, o) in all {
            self.shelf.get(&s.image).with_context(|| o.map(|o| o.to_string()).unwrap_or_default())?;
        }
        for n in &self.scene.preload {
            if self.shelf.has(n) {
                self.shelf.get(n)?;
            }
        }
        Ok(())
    }
}
