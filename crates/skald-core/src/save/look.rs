//! Aussehen im Spielstand, das nicht aus einer Zahl besteht: getauschte Materialien und Lampen mit allen ihren Werten.
use crate::{
    scene::LightDesc,
    world::{Entity, World},
};
use anyhow::{Context, Result};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

/// Eine Lampe ohne ihre Stärke, die einen eigenen Wert hat: Sie ändert sich am häufigsten
pub(super) fn lamp(e: &Entity) -> Option<Value> {
    let mut v = serde_json::to_value(e.light.as_ref()?).ok()?;
    v.as_object_mut()?.remove("power");
    Some(v)
}
impl World {
    pub(super) fn put_look(&mut self, id: u32, m: &Map<String, Value>) {
        if let Some(p) = m.get("paint").map(|p| BTreeMap::deserialize(p).unwrap_or_default())
            && let Err(e) = self.repaint(id, p)
        {
            log::warn!("save: {e:#}");
        }
        if let Some(l) = m.get("lamp").filter(|l| l.is_object())
            && let Err(e) = self.put_lamp(id, l)
        {
            log::warn!("save: {e:#}");
        }
    }
    fn put_lamp(&mut self, id: u32, v: &Value) -> Result<()> {
        let Some(e) = self.get(id) else { return Ok(()) };
        let mut v = v.clone();
        v["power"] = json!(e.light.as_ref().and_then(|l| l.power));
        let l: LightDesc = serde_json::from_value(v).context("the saved lamp does not fit this version of the game")?;
        l.check("the saved lamp", !e.model.is_empty() && e.char.is_none(), &self.pictures)?;
        self.get_mut(id).unwrap().light = Some(l);
        Ok(())
    }
}
