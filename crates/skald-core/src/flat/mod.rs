//! Die 2D-Seite der Welt: Leinwand, Ebenen, Bilder und Kamera. Dinge sind dieselben wie in 3D, nur mit einem Bild statt
//! eines Modells: Skripte, Ereignisse, Spielstände, Bots und Oberfläche wissen nichts davon.
mod bodies;
mod cam;
mod card;
mod chain;
mod light;
mod paint;
mod shelf;
mod sprite;
mod stage;
mod tiles;
mod view;
mod water;

pub use bodies::{Body2, angle};
pub use cam::Eye2;
pub use shelf::{Drawn, Laid, Shelf};
pub use sprite::Sprite;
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
    pub shelf: Arc<Shelf>,
    /// Karten und alles Feste
    pub stage: Stage,
    /// Lose Körper und Gelenke
    pub space: Space,
    pub pools: Vec<Pool>,
}
impl Plane {
    pub fn new(a: &Assets, d: &FlatDesc) -> Self {
        Self {
            desc: d.clone(),
            eye: Eye2::new(&d.canvas),
            shelf: a.shelf.clone(),
            stage: Stage::default(),
            space: Space::new(d.canvas.gravity),
            pools: d.pools.iter().map(Pool::new).collect(),
        }
    }
}

impl World {
    pub fn is_flat(&self) -> bool {
        self.flat.is_some()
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
                    s.play = o.play;
                }
                s
            });
        }
    }
    /// Ein Bild Spielzeit für alles, was nur es in 2D gibt
    pub(crate) fn step_flat(&mut self) {
        if self.flat.is_none() {
            return self.play_sprites();
        }
        // Was an anderem hängt, muss schon dort sein, wo ein Skript dieses hingestellt hat
        self.follow();
        self.step_bodies();
        self.follow();
        self.play_sprites();
        self.move_eye();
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
