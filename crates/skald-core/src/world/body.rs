//! Festkörper der Dinge: ein- und ausschalten, mit ihrem Ding umziehen.
use super::World;
use anyhow::{Result, ensure};

impl World {
    /// Festkörper aus- oder einschalten. Er entsteht dort, wo das Ding jetzt ist.
    pub fn collider(&mut self, id: u32, on: bool) -> Result<()> {
        let Some(i) = self.index(id) else { return Ok(()) };
        let e = &mut self.entities[i];
        let Some(b) = &mut e.body else {
            ensure!(!on, "'{}' has no collider", if e.name.is_empty() { &e.model } else { &e.name });
            return Ok(());
        };
        if b.on == on {
            return Ok(());
        }
        (b.on, b.at) = (on, (e.pos, e.rot, e.scale));
        match on {
            false => self.phys.remove(id),
            true if b.mass > 0.0 => self.phys.dynamic(id, &b.desc, e.pos, e.rot, e.scale, b.mass)?,
            true => self.phys.fixed(id, &b.desc, &e.model, e.pos, e.rot, e.scale)?,
        }
        Ok(())
    }
    /// Feste Körper dorthin setzen, wo ihr Ding jetzt steht.
    pub fn place_colliders(&mut self) {
        for e in &mut self.entities {
            let at = (e.pos, e.rot, e.scale);
            if let Some(b) = &mut e.body
                && b.on
                && b.mass <= 0.0
                && b.at != at
            {
                b.at = at;
                self.phys.place(e.id, &b.desc, &e.model, at.0, at.1, at.2);
            }
        }
    }
}
