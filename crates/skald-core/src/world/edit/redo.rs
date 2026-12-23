//! Ein einzelnes Ding nach neuer Beschreibung ändern, an Ort und Stelle.
use super::{
    super::{Body, World},
    plan::Own,
};
use crate::scene::EntityDesc;
use anyhow::{Context, Result};
use std::sync::Arc;

impl World {
    /// Lässt sich dieses Ding ändern, ohne neu zu entstehen?
    pub(super) fn fits(&self, o: &Own, d: &EntityDesc) -> bool {
        let one = if let [id] = o.ids[..] { self.get(id) } else { None };
        one.is_some_and(|e| {
            e.char.is_none() && d.character.is_none() && e.rope.is_none() && d.rope.is_none() && e.model == d.model
        })
    }
    /// Ein Ding an Ort und Stelle nach neuer Beschreibung
    pub fn redo(&mut self, id: u32, d: &EntityDesc) -> Result<()> {
        self.check_paint(d)?;
        self.phys.remove(id);
        let y = if d.ground { self.ground(d.pos.x, d.pos.z) } else { 0.0 };
        let e = self.get_mut(id).context("the thing is gone")?;
        e.describe(d);
        e.pos.y += y;
        e.name.clone_from(&d.name);
        e.paint = (!d.paint.is_empty()).then(|| Arc::new(d.paint.clone()));
        e.body = d.collider.as_ref().map(|c| body(Arc::new(c.clone()), d.mass));
        let solid = e.body.is_some();
        if self.flat.is_some() {
            self.undress2(id);
            return self.dress2(id, d);
        }
        if solid { self.collider(id, true) } else { Ok(()) }
    }
}
fn body(desc: Arc<crate::scene::ColliderDesc>, mass: f32) -> Body {
    Body { desc, mass, on: false, at: Default::default(), rode: Default::default() }
}
