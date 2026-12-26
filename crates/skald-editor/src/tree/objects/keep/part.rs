use super::look::{Look, aim_from, hang, stands};
use skald_core::{
    scene::{
        EntityDesc, SceneDesc,
        object::{self, Place},
    },
    world::World,
};
use skald_edit::{Value, json};
use std::collections::HashMap;

type Parts = (Vec<(String, Value)>, Vec<String>, HashMap<u32, String>);

const NEAR: f32 = 1e-3;

fn place(d: &EntityDesc) -> Place {
    Place { pos: d.pos, rot: d.quat(), scale: d.scale.vec() }
}
fn moved(with: &mut Value, now: Place, before: Place) {
    let mut d = EntityDesc::default();
    hang(&mut d, now);
    let mut all = json!({ "rot": [0, 0, 0], "scale": 1 });
    stands(&d, &mut all);
    let same = [
        ("pos", now.pos.abs_diff_eq(before.pos, NEAR)),
        ("rot", 1.0 - now.rot.dot(before.rot).abs() < 1e-6),
        ("scale", now.scale.abs_diff_eq(before.scale, NEAR)),
    ];
    for (key, _) in same.into_iter().filter(|(_, same)| !same) {
        with[key] = all[key].take();
    }
}

impl Look<'_> {
    pub fn original(&self, w: &World, prefab: &str, i: usize) -> Option<EntityDesc> {
        let scene: &SceneDesc = w.scene.prefabs.get(prefab)?;
        let mut d = scene.entity.get(i)?.clone();
        let car = scene.vehicle.iter().find(|v| v.name == d.name && (i == 0 || !d.name.is_empty()));
        d.components.extend(car.map(|car| ("vehicle".to_string(), json!(car))));
        Some(d)
    }
    pub fn parts(&mut self, w: &World, prefab: &str, ids: &[u32]) -> Parts {
        let (mut parts, mut gone, mut paths) = Parts::default();
        let Some(scene) = w.scene.prefabs.get(prefab).cloned() else { return (parts, gone, paths) };
        let is_new = scene.entity.first().and_then(|e| e.hang.as_ref()).is_some_and(|h| h.is_root);
        if !is_new {
            return (parts, gone, paths);
        }
        let mut there = vec![false; scene.entity.len()];
        there[0] = true;
        for id in ids.iter().skip(1) {
            let Some(origin) = w.get(*id).and_then(|e| e.origin.clone()) else { continue };
            let Some(i) = scene.entity.iter().position(|e| e.origin.as_ref() == Some(&origin)) else { continue };
            there[i] = true;
            let name = scene.entity[i].name.clone();
            let with = self.part(w, *id, &scene, (prefab, i)).unwrap_or_else(|| json!({}));
            let differs = with.as_object().is_some_and(|all| !all.is_empty());
            if name.is_empty() {
                let what = format!("one without a name in {prefab}");
                self.lost.parts.extend(differs.then_some(what));
                continue;
            }
            paths.insert(*id, name.clone());
            parts.extend(differs.then_some((name, with)));
        }
        for (i, e) in scene.entity.iter().enumerate().filter(|(i, e)| !there[*i] && !e.name.is_empty()) {
            let up = scene.entity[i].hang.as_ref().and_then(|h| h.parent);
            gone.extend(up.is_some_and(|up| there[up]).then(|| e.name.clone()));
        }
        (parts, gone, paths)
    }
    fn part(&mut self, w: &World, id: u32, scene: &SceneDesc, (prefab, i): (&str, usize)) -> Option<Value> {
        let mut now = self.desc(w, id)?;
        let mut before = self.original(w, prefab, i)?;
        let hang = before.hang.clone()?;
        let link = w.tree.link(id);
        aim_from(&mut now, w.place_now(link.parent?));
        aim_from(&mut before, place(scene.entity.get(hang.parent?)?));
        let mut with = Value::Object(object::changed(&now, &before, self.known));
        if !before.components.contains_key("wheel") {
            moved(&mut with, link.local, hang.local);
        }
        if link.active != hang.active {
            with["active"] = link.active.into();
        }
        Some(with)
    }
}
