use crate::{EntityDesc, SceneDesc};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub(crate) fn idle(scene: &SceneDesc) -> Vec<String> {
    let all = std::iter::once(scene).chain(scene.prefabs.values().map(|p| &**p));
    let things = all.flat_map(|s| s.entity.iter().chain(s.place.iter().map(|p| &p.base)));
    let mut first: BTreeMap<&str, &EntityDesc> = BTreeMap::new();
    for e in things {
        let wanted = |c: &(&String, &Value)| c.0 != "wheel" && c.1.get("active") != Some(&json!(false));
        for (name, _) in e.components.iter().filter(wanted) {
            first.entry(name.as_str()).or_insert(e);
        }
    }
    first.into_iter().map(|(name, e)| told(name, e)).collect()
}
fn told(name: &str, e: &EntityDesc) -> String {
    let at = e.origin.as_ref().map(|o| o.to_string()).unwrap_or_default();
    if name == "camera" {
        return format!("{at}: a camera on an object does nothing yet, so set the view with [camera] in the scene");
    }
    format!(
        "{at}: the component '{name}' does nothing yet, so write this object as [[entity]] with parts in a file of \
         its own"
    )
}
