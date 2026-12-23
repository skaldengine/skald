//! Dinge ohne Skelett, die ein Skript bewegt: `e:slide(…)`.
use super::World;
use crate::phys::{Slid, SlideDesc};
use anyhow::{Context, Result, ensure};
use glam::Vec3;

impl World {
    /// Das Ding so weit wie möglich um `way` bewegen und sagen, woran es stieß
    pub fn slide_thing(&mut self, id: u32, way: Vec3, d: &SlideDesc) -> Result<Slid> {
        let Some(i) = self.index(id) else { return Ok(Slid::default()) };
        let e = &self.entities[i];
        ensure!(e.char.is_none(), "characters walk by themselves, set 'vel' instead of calling slide");
        let loose = e.body.as_ref().is_some_and(|b| b.mass > 0.0);
        ensure!(!loose, "a loose body moves by itself. Leave out its mass, or push it with e:kick");
        let (h, dt) = (self.height.clone(), self.dt);
        // Hat ein Skript es in diesem Bild schon versetzt, zählt die neue Stelle
        self.settle_body(i);
        let s = self.phys.slide_thing(id, way, d, h.as_deref(), dt);
        let s = s.context("slide needs a thing with a collider")?;
        self.touch(id);
        self.entities[i].pos += s.way;
        self.settle_body(i);
        Ok(s)
    }
}
