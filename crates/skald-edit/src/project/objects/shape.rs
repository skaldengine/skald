use super::{New, Stage};
use crate::{Value, json, project::Project};
use anyhow::{Context, Result};
use serde_json::Map;
use skald_props::{
    forms,
    shapes::{self, Shape},
};

impl Project {
    pub fn supply_form(&mut self, model: &str) -> Result<()> {
        forms::supply(&self.game, forms::find(model))?;
        self.supply_block()
    }
    pub fn supply_shape(&mut self, kind: &str) -> Result<()> {
        self.supply_form(found(kind)?.model)
    }
    fn supply_block(&mut self) -> Result<()> {
        if self.material(forms::MATERIAL).is_ok() {
            return Ok(());
        }
        self.open_or_create("materials.toml")?;
        let look = json!({ "a": { "set": forms::MATERIAL, "size": 1.0 } });
        self.add_table("materials.toml", forms::MATERIAL, false, look).map(drop)
    }
    pub(crate) fn add_shape(&mut self, stage: &Stage, kind: &str, mut new: New, dry: bool) -> Result<String> {
        let mut with = shape_values(kind)?;
        with.append(&mut new.with);
        let path = self.add_object(stage, &New { with, word: Some(kind), ..new })?;
        if !dry {
            forms::supply(&self.game, found(kind)?.form())?;
        }
        self.supply_block()?;
        Ok(path)
    }
}
fn found(kind: &str) -> Result<&'static Shape> {
    shapes::find(kind).with_context(|| format!("there is no shape '{kind}', only {}", shapes::NAMES.join(", ")))
}
pub fn shape_values(kind: &str) -> Result<Map<String, Value>> {
    let s = found(kind)?;
    let mut collider = json!({ "shape": s.collider });
    if !s.size.is_empty() {
        collider["size"] = json!(s.size);
        collider["offset"] = json!(s.offset);
    }
    Ok(Map::from_iter([("model".into(), json!(s.model)), ("collider".into(), collider)]))
}
