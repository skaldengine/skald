//! Festkörper der Dinge: ein- und ausschalten, mit ihrem Ding umziehen.
mod seat;

use super::{Body, World};
use crate::{assets::Height, phys::tell, scene::ColliderDesc};
use anyhow::{Result, bail, ensure};
use glam::Vec3;
use std::sync::Arc;

impl World {
    /// Gelände unter lose Teile legen
    pub fn tiles(&mut self) {
        let h = self.height.as_deref().unwrap_or(Height::flat());
        if !h.is_none() {
            self.phys.tiles(h, self.dt);
        }
    }
    /// Festkörper aus- oder einschalten. Er entsteht dort, wo das Ding jetzt ist.
    pub fn collider(&mut self, id: u32, on: bool) -> Result<()> {
        let Some(i) = self.index(id) else { return Ok(()) };
        let e = &mut self.entities[i];
        let Some(b) = &mut e.body else {
            ensure!(!on, "'{}' has no collider", if e.name.is_empty() { &e.model } else { &e.name });
            return Ok(());
        };
        // Was in Stücken liegt, hat erst wieder einen, wenn es ganz ist. Eine Tür fällt sonst unsichtbar ins Schloss
        if b.on == on || on && self.wrecks.list.contains_key(&id) {
            return Ok(());
        }
        ensure!(
            !on || e.falls <= 0.0 || b.desc.shape != "mesh",
            "'{}' has falls, but a mesh cannot fall: give its collider the shape hull, box, sphere, capsule or cylinder",
            if e.name.is_empty() { &e.model } else { &e.name }
        );
        if on && b.mass > 0.0 {
            self.may_carry(id)?;
        }
        let e = &self.entities[i];
        match on {
            false if e.boat.is_some() => self.phys.strip_deck(id),
            false => self.phys.clear(id),
            true => {
                let seat = self.seat_of(id);
                self.enter(i, seat, None)?;
            }
        }
        let e = &mut self.entities[i];
        let Some(b) = &mut e.body else { return Ok(()) };
        (b.on, b.at, b.rode) = (on, (e.pos, e.rot, e.scale), (e.pos, e.rot));
        if b.mass > 0.0 && !self.tree.children(id).is_empty() { self.seat_below(id) } else { Ok(()) }
    }
    /// Eigenheiten eines Festkörpers ändern: Schwere, Bremsen, Sperren, Schwerpunkt, Förderband
    pub fn change_nature(&mut self, id: u32, f: impl FnOnce(&mut ColliderDesc)) -> Result<()> {
        let Some(i) = self.index(id) else { return Ok(()) };
        let e = &mut self.entities[i];
        let Some(b) = &mut e.body else {
            bail!("'{}' has no collider", if e.name.is_empty() { &e.model } else { &e.name })
        };
        let mut d = (*b.desc).clone();
        f(&mut d);
        if b.on {
            self.phys.change_nature(id, &d, e.scale, b.mass)?;
        }
        b.desc = Arc::new(d);
        Ok(())
    }
    /// Ein Ding, das irgendwo hing, wird ein loser Körper und behält seinen Schwung.
    pub fn loosen(&mut self, id: u32, desc: ColliderDesc, mass: f32) -> Result<()> {
        ensure!(mass > 0.0, "a loose thing needs a mass in kg");
        self.may_carry(id)?;
        let dt = self.dt.max(1e-3);
        let Some(i) = self.index(id) else { return Ok(()) };
        self.phys.remove(id);
        let e = &mut self.entities[i];
        e.attach = None;
        let vel = (e.pos - e.prev.w_axis.truncate()) / dt;
        e.body = Some(Body { desc: Arc::new(desc), mass, on: false, at: Default::default(), rode: Default::default() });
        if self.tree.parent(id).is_some() {
            self.hang_in_place(id, None)?;
        }
        self.collider(id, true)?;
        self.phys.impulse(id, vel.clamp_length_max(12.0), Vec3::ZERO);
        Ok(())
    }
    /// Beginn eines Bildes: Feste Körper umziehen und merken, wie weit, damit Figuren darauf mitfahren.
    pub fn track_colliders(&mut self) {
        self.phys.begin(self.dt);
        self.place_colliders();
        let mut from = 0;
        while let Some(i) = self.entities.next_touched(from) {
            from = i + 1;
            let e = &self.entities[i];
            let at = (e.pos, e.rot);
            if e.body.as_ref().is_none_or(|b| b.rode == at) {
                continue;
            }
            let e = &mut self.entities[i];
            // Auch was zerbrach und keinen eigenen Körper mehr hat, nimmt auf dem Rest mit, der noch steht
            if let Some(b) = e.body.as_mut().filter(|b| b.mass <= 0.0) {
                self.phys.note(e.id, b.rode, at);
                b.rode = at;
            }
        }
    }
    /// Feste Körper dorthin setzen, wo ihr Ding jetzt steht.
    pub fn place_colliders(&mut self) {
        let mut from = 0;
        while let Some(i) = self.entities.next_touched(from) {
            from = i + 1;
            self.settle_body(i);
        }
    }
    /// In einer Welt, die bearbeitet wird: Körper stehen, wo ihr Ding steht, und niemand fährt auf ihnen mit
    pub(super) fn rest_colliders(&mut self) {
        self.place_colliders();
        // Auch was seinen Halt verliert, bleibt hier, wo es hingestellt wurde
        self.phys.shaken.clear();
        let mut from = 0;
        while let Some(i) = self.entities.next_touched(from) {
            from = i + 1;
            let e = &self.entities[i];
            let at = (e.pos, e.rot);
            if e.body.as_ref().is_some_and(|b| b.rode != at) {
                self.entities[i].body.iter_mut().for_each(|b| b.rode = at);
            }
        }
    }
    pub(crate) fn settle_body(&mut self, i: usize) {
        let e = &self.entities[i];
        let at = (e.pos, e.rot, e.scale);
        if e.boat.is_some() && at.0.is_finite() && at.1.is_finite() {
            self.phys.berth(e.id, at.0, at.1);
        }
        self.phys.move_ruin(e.id, at.0, at.1);
        if e.body.as_ref().is_none_or(|b| !b.on || b.at == at) {
            return;
        }
        let host = self.phys.core(e.id);
        let rel = (host != e.id).then(|| self.place_in(host, e.id));
        let e = &mut self.entities[i];
        if let Some(b) = &mut e.body {
            // Ein Skript hat durch 0 geteilt: Das Ding bleibt, wo es zuletzt war
            if !(at.0.is_finite() && at.1.is_finite() && at.2.is_finite()) {
                (e.pos, e.rot, e.scale) = b.at;
                let who = if e.name.is_empty() { &e.model } else { &e.name };
                tell(&format!("'{who}' stays where it was, its new place, turn or size is not a number"));
                return;
            }
            let same = b.at.2 == at.2;
            b.at = at;
            if let Some(rel) = rel {
                return self.phys.fit_shape(e.id, &b.desc, &e.model, (rel.pos, rel.rot), rel.scale, same);
            }
            match b.mass > 0.0 {
                // Nur ein Skript bewegt lose Körper von außen
                true => self.phys.put(e.id, at.0, at.1, false),
                false if same => self.phys.shift(e.id, &b.desc, at.0, at.1, at.2),
                false => self.phys.place(e.id, &b.desc, &e.model, at.0, at.1, at.2),
            }
        }
    }
}
