use super::{add_free, named};
use anyhow::Result;
use skald_edit::{Item, Project, Value, json};

const PLACES: [(&str, f32, f32); 4] = [("fl", -0.8, -1.1), ("fr", 0.8, -1.1), ("bl", -0.8, 1.1), ("br", 0.8, 1.1)];

pub fn wheels(p: &mut Project, item: Item) -> Result<Item> {
    let (file, path) = named(p, item)?;
    let find = |p: &Project| p.objects(&file).and_then(|all| p.object_item(&all, all.at(&path)?)).unwrap_or(item);
    let item = find(p);
    let has = |p: &Project, component: &str| {
        p.object_at(item).is_some_and(|(all, i)| p.object_values(&all, i).has(component))
    };
    let mut put = |component: &str, value: Value| match has(p, component) {
        true => Ok(()),
        false => p.set(item, component, value),
    };
    put("collider", json!({ "shape": "box", "size": [0.8, 0.4, 1.6], "offset": [0, 0.8, 0] }))?;
    put("body", json!({ "mass": 400 }))?;
    put("vehicle", json!(true))?;
    for (name, x, z) in PLACES {
        let wheel = if z < 0.0 { json!({ "steer": true }) } else { json!(true) };
        add_free(p, &file, Some(item), &format!("wheel_{name}"), None, json!({ "pos": [x, 0.35, z], "wheel": wheel }))?;
    }
    Ok(find(p))
}
