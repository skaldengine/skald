use super::{At, Components, Fault, Object, Path, Values, read::Node};
use crate::Scale;
use glam::Vec3;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

pub(super) fn finish(node: Node, parent: Option<usize>, known: &Components) -> Result<Object, Fault> {
    let Node { path, named, prefab, part, at, by } = node;
    let path = Path::new(&path).map_err(|text| by.fault(text))?;
    let mut components = BTreeMap::new();
    for (word, stated) in part.components {
        let Some(stated) = stated else { continue };
        match known.find(&word) {
            Ok(component) => {
                if let Some(field) = component.missing(&stated) {
                    return by.fail(format!("'{path}': {word} needs '{}'", field.name));
                }
            }
            Err(_) if known.is_open() => {}
            Err(text) => return by.fail(text),
        }
        components.insert(word, stated);
    }
    let mut own = part.own;
    let yes = |own: &mut Values, key: &str, plain: bool| take(own, key).and_then(|s| s.0.as_bool()).unwrap_or(plain);
    let tags = take(&mut own, "tags").map(|(v, at)| {
        let tags = Vec::<String>::deserialize(&v);
        tags.map_err(|_| at.fault("tags has to be a list of words: tags = [\"tree\"]"))
    });
    Ok(Object {
        pos: told(
            &mut own,
            "pos",
            Vec3::ZERO,
            |v| skald_2d::de::point(v).ok(),
            "has to be [x, y, z], or [x, y] in 2D",
        )?,
        rot: told(
            &mut own,
            "rot",
            [0.0; 3],
            |v| skald_2d::de::turn(v).ok(),
            "has to be [turn, tilt, roll] in degrees",
        )?,
        scale: told(&mut own, "scale", Vec3::ONE, scale, "has to be one number, two or three")?,
        socket: take(&mut own, "at").and_then(|(v, _)| v.as_str().map(String::from)),
        ground: yes(&mut own, "ground", false),
        active: yes(&mut own, "active", true),
        visible: yes(&mut own, "visible", true),
        save: yes(&mut own, "save", false),
        tags: tags.transpose()?.unwrap_or_default(),
        looks: own,
        path,
        named,
        parent,
        prefab,
        components,
        at,
        by,
    })
}
fn take(own: &mut Values, key: &str) -> Option<(Value, At)> {
    own.remove(key).map(|s| (s.value, s.at))
}
fn told<T>(own: &mut Values, key: &str, plain: T, read: impl Fn(&Value) -> Option<T>, wrong: &str) -> Result<T, Fault> {
    let Some((value, at)) = take(own, key) else { return Ok(plain) };
    read(&value).ok_or_else(|| at.fault(format!("{key} {wrong}")))
}
fn scale(value: &Value) -> Option<Vec3> {
    Scale::deserialize(value).ok().map(Scale::vec)
}
