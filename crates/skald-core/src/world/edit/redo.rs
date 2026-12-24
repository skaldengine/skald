//! Ein einzelnes Ding nach geänderter Beschreibung, ohne dass es neu entsteht: Wer es kennt, kennt es weiter.
use super::super::{Body, World, spawn::check_plane};
use crate::scene::{ColliderDesc, EntityDesc};
use anyhow::{Context, Result};
use std::sync::Arc;

impl World {
    /// Lässt sich dieses Ding so ändern? Ein anderes Modell, eine andere Figur, andere Bauteile, Seile und Autos
    /// entstehen neu
    pub fn can_redo(&self, id: u32, d: &EntityDesc) -> bool {
        let Some(e) = self.get(id) else { return false };
        let same = match (&e.char, &d.character) {
            (Some(c), Some(n)) => c.name == *n && (d.model.is_empty() || d.model == e.model),
            (None, None) => e.model == d.model,
            _ => false,
        };
        let same = same && e.parts.as_deref().map_or(d.parts.is_empty(), |p| *p == d.parts);
        same && e.rope.is_none() && d.rope.is_none() && self.car(id).is_none() && d.car.is_none()
    }
    /// Ein Ding an Ort und Stelle nach neuer Beschreibung
    pub fn redo(&mut self, id: u32, d: &EntityDesc) -> Result<()> {
        self.check_paint(d)?;
        self.check_light(d)?;
        check_plane(d)?;
        self.phys.remove(id);
        let y = if d.ground { self.ground(d.pos.x, d.pos.z) } else { 0.0 };
        let e = self.get_mut(id).context("the thing is gone")?;
        let (effect, size) = (e.effect.take(), e.scale);
        e.describe(d);
        e.pos.y += y;
        if let Some(c) = &e.char {
            e.scale *= c.desc.scale;
        }
        e.name.clone_from(&d.name);
        e.paint = (!d.paint.is_empty()).then(|| Arc::new(d.paint.clone()));
        e.body = d.collider.as_ref().map(|c| body(Arc::new(c.clone()), d.mass));
        e.boat = d.boat.clone().map(Arc::new);
        let (solid, other, resized) = (e.body.is_some(), e.effect != effect, e.scale != size);
        if let Some(b) = &d.boat {
            let e = self.get(id).context("the thing is gone")?;
            let (pos, rot, scale) = (e.pos, e.rot, e.scale.x);
            self.phys.launch(id, b, pos, rot, scale)?;
        }
        if solid {
            self.collider(id, true)?;
        }
        if other {
            self.stop_effect(id);
            self.start_effect(id)?;
        }
        self.redress2(id, d, resized)
    }
}
fn body(desc: Arc<ColliderDesc>, mass: f32) -> Body {
    Body { desc, mass, on: false, at: Default::default(), rode: Default::default() }
}
