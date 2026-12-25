//! Was keinen Halt mehr hat, stürzt nach: Ein Ding mit `falls` steht fest, solange es unter sich etwas Festes hat.
use super::{World, things::FALLS};

impl World {
    /// Nach dem Rechenschritt, sobald sich irgendwo Festes geändert hat. Fällt etwas, sieht das nächste Bild nach, was
    /// darauf stand
    pub(crate) fn tend_stand(&mut self) {
        let shaken = std::mem::take(&mut self.phys.shaken);
        if shaken.is_empty() {
            return;
        }
        let mut k = 0;
        while let Some(i) = self.entities.next(k, FALLS) {
            k = i + 1;
            let e = &self.entities[i];
            let (id, kg) = (e.id, e.falls);
            if !self.phys.is_shaken(id, &shaken) || self.is_carried(id) {
                continue;
            }
            if self.wrecks.list.contains_key(&id) {
                self.lose_footing(id);
                continue;
            }
            let Some(b) = e.body.as_ref().filter(|b| b.on) else { continue };
            if self.phys.stands_on(id, None, |x, z| self.ground(x, z)) {
                continue;
            }
            let desc = (*b.desc).clone();
            if let Err(e) = self.loosen(id, desc, kg) {
                log::warn!("something with 'falls' lost its support but stays in the air: {e:#}");
            }
        }
    }
}
