//! Flugzeuge vor dem Rechenschritt. Ohne eines kostet das nur einen Blick auf die Marken der Dinge.
use crate::world::{PLANE, World};

impl World {
    pub(super) fn fly(&mut self) {
        let dt = self.dt;
        if dt <= 0.0 {
            return;
        }
        let mut k = 0;
        while let Some(i) = self.entities.next(k, PLANE) {
            k = i + 1;
            let e = &self.entities[i];
            let (id, pos) = (e.id, e.pos);
            if e.plane.as_ref().is_none_or(|f| self.phys.parked(id, f)) {
                continue;
            }
            let wind = self.wind_at(pos);
            let Self { entities, phys, .. } = self;
            if let Some(f) = &mut entities[i].plane {
                phys.fly(id, f, wind, dt);
            }
        }
    }
}
