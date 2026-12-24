//! Zerbrochenes im Spielstand: was gerissen ist, was klafft, was noch steht und wo die Trümmer
//! eines Bauwerks und schwere Brocken liegen. Kleine Trümmer gehören nicht dazu.
use crate::world::{Broken, World};
use serde::Deserialize;
use serde_json::{Map, Value};

const KEY: &str = "broken";

impl World {
    /// Zu den Unterschieden eines Dings dazuschreiben, was an ihm gebrochen ist
    pub(super) fn note_broken(&self, id: u32, m: &mut Map<String, Value>) {
        if !self.wrecks.touched(id) {
            return;
        }
        // Zerbrochenes hat keinen eigenen Festkörper mehr, seine Stücke haben ihn. Ganz soll es ihn wieder haben
        if self.wrecks.list.contains_key(&id) {
            m.remove("solid");
        }
        let how = self.broken(id).filter(|b| !b.is_whole()).map(|b| Broken { lies: self.rubble(id), ..b });
        if let Some(v) = how.and_then(|b| serde_json::to_value(b).ok()) {
            m.insert(KEY.into(), v);
        }
    }
    /// Nach dem Laden wieder brechen lassen, wenn das Ding an seinem Platz ist
    pub(super) fn break_again(&mut self, id: u32, m: &Map<String, Value>) {
        if let Some(how) = m.get(KEY).and_then(|b| Broken::deserialize(b).ok()) {
            self.break_like(id, &how, None, true);
        }
    }
}
