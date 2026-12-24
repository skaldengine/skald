//! Feuer im Spielstand: was brennt und wie weit, was angebrannt oder verbrannt ist.
use crate::world::{Blaze, World};
use serde::Deserialize;
use serde_json::{Map, Value};

const KEY: &str = "fire_on";

impl World {
    /// Zu den Unterschieden eines Dings dazuschreiben, wie es brennt. Bloße Wärme vergisst der Spielstand
    pub(super) fn note_burnt(&self, id: u32, m: &mut Map<String, Value>) {
        let how = self.fires.get(id).filter(|b| b.lit || b.burnt > 0.0);
        if let Some(v) = how.and_then(|b| serde_json::to_value(b).ok()) {
            m.insert(KEY.into(), v);
        }
    }
    /// Nach dem Laden brennt es dort weiter. Farbe, Körper und Sichtbarkeit stehen schon bei den anderen Werten
    pub(super) fn burn_again(&mut self, id: u32, m: &Map<String, Value>) {
        if let Some(b) = m.get(KEY).and_then(|b| Blaze::deserialize(b).ok()).filter(Blaze::is_sane) {
            self.fires.put(id, b);
        }
    }
}
