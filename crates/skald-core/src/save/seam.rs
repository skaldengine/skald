//! Der nahtlose Wechsel und das Gedächtnis der Szenen: Was mitkam, steht dort, wo es ankam, und nicht, wo es in dieser
//! Szene zuletzt stand. In der, aus der es kommt, ist es nicht mehr.
use crate::world::World;
use serde_json::{Map, Value};

impl World {
    /// Was von dieser Szene oder Zone aufgeschrieben ist
    fn written(&mut self, place: &str) -> Option<&mut Map<String, Value>> {
        self.store.get_mut("_world")?.get_mut(place)?.as_object_mut()
    }
    /// Das Ding `from` aus `old` ist jetzt das Ding `to`
    pub(crate) fn arrived(&mut self, old: &World, (from, to): (u32, u32)) {
        let here = self.base(to).map(|(place, b)| (place.to_string(), b.1.clone()));
        if let Some((place, key)) = here
            && let Some(m) = self.written(&place)
        {
            m.remove(&key);
        }
        let there = old.made().find(|m| m.1.id == from).map(|m| m.0);
        if let Some(key) = there
            && let Some(m) = self.written(&old.scene_name)
        {
            m.remove(&key);
        }
    }
    /// Hielt `by` dieses Ding schon, als es diese Szene zuletzt verließ? Dann ist es dasselbe und kein zweites
    pub(crate) fn took(&self, name: &str, model: &str, by: u32) -> Option<u32> {
        let id = self.find(name).filter(|_| !name.is_empty())?;
        let (place, b) = self.base(id)?;
        let held = self.store.get("_world")?.get(place)?.get(&b.1)?.get("held")?;
        let same = self.get(id)?.model == model && self.key_of(by).as_deref() == held.get("by")?.as_str();
        same.then_some(id)
    }
}
