//! Eine Szene mit allen Prefabs darin als eine einzige Liste von Dingen. Ein Prefab in einer Szene ist dort nur ein
//! Verweis und eine Liste von Änderungen. Jedes Ding daraus bekommt eine neue Nummer: die alte, mit der des Verweises
//! verrechnet. So stehen sie auch in den Dateien.
use super::{
    Project,
    yaml::{Thing, id},
};
use crate::project::short;
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

/// So tief dürfen Prefabs ineinanderstecken
const DEEP: usize = 32;
/// Mehr Dinge gehören in keine Szene
const MOST: usize = 1_000_000;
/// Ein Prefab in einer Szene
const PREFAB: u32 = 1001;
/// Längste Liste, die eine Änderung anlegen darf
const LONG: usize = 1000;

#[derive(Default)]
pub struct World {
    pub things: HashMap<i64, Thing>,
    /// In der Reihenfolge der Datei
    pub order: Vec<i64>,
    /// Verweis auf etwas in einem Prefab → das Ding selbst
    pub same: HashMap<i64, i64>,
}
impl World {
    pub fn add(&mut self, t: Thing) {
        let i = t.id;
        if self.things.insert(i, t).is_none() {
            self.order.push(i);
        }
    }
    /// Nummer des Dings, das wirklich dasteht
    pub fn real(&self, mut id: i64) -> i64 {
        for _ in 0..DEEP * 2 {
            let Some(n) = self.same.get(&id) else { break };
            id = *n;
        }
        id
    }
    pub fn all(&self, class: u32) -> impl Iterator<Item = &Thing> {
        self.order.iter().filter_map(|i| self.things.get(i)).filter(move |t| t.class == class)
    }
    /// Alles daraus als Teil des Prefabs mit dieser Nummer
    fn shift(self, own: i64) -> Self {
        let mut out = Self::default();
        for i in &self.order {
            if let Some(mut t) = self.things.get(i).cloned() {
                t.id = mix(own, *i);
                links(&mut t.j, own);
                out.add(t);
            }
        }
        out.same = self.same.iter().map(|(a, b)| (mix(own, *a), mix(own, *b))).collect();
        out
    }
    /// Oberste Dinge: Sie hängen an nichts
    fn tops(&self) -> Vec<i64> {
        let mut all: Vec<&Thing> = self.all(4).chain(self.all(224)).collect();
        all.retain(|t| !self.things.contains_key(&self.real(id(&t.j["m_Father"]))));
        all.into_iter().map(|t| t.id).collect()
    }
}
fn mix(own: i64, id: i64) -> i64 {
    (own ^ id) & i64::MAX
}
/// Verweise in derselben Datei. Die anderen nennen dazu eine Kennung
fn links(v: &mut Value, own: i64) {
    match v {
        Value::Object(o) if o.contains_key("fileID") => {
            let i = o["fileID"].as_str().and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
            if !o.contains_key("guid") && i != 0 {
                o.insert("fileID".into(), mix(own, i).to_string().into());
            }
        }
        Value::Object(o) => o.values_mut().for_each(|x| links(x, own)),
        Value::Array(a) => a.iter_mut().for_each(|x| links(x, own)),
        _ => {}
    }
}
/// Einen Wert ändern. `way` sieht so aus: `m_Materials.Array.data[0]`
fn set(j: &mut Value, way: &str, to: Value) {
    let mut at = j;
    for k in way.split('.').filter(|k| *k != "Array") {
        if k == "size" {
            return;
        }
        if let Some(n) = k.strip_prefix("data[").and_then(|k| k.strip_suffix(']')).and_then(|k| k.parse().ok()) {
            if !at.is_array() {
                *at = json!([]);
            }
            let Some(a) = at.as_array_mut().filter(|_| n < LONG) else { return };
            if a.len() <= n {
                a.resize(n + 1, Value::Null);
            }
            at = &mut a[n];
        } else {
            if !at.is_object() {
                *at = json!({});
            }
            at = &mut at[k];
        }
    }
    *at = to;
}

impl Project {
    /// Alles aus einer Szene oder einem Prefab. `None`: Die Datei lässt sich nicht lesen
    pub fn load(&mut self, path: &Path, deep: usize) -> Result<Option<World>> {
        ensure!(deep < DEEP, "{} contains itself, or prefabs are nested too deeply", short(path));
        let Some(file) = self.file(path) else { return Ok(None) };
        let mut w = World::default();
        for t in file.iter().filter(|t| t.class != PREFAB) {
            if !t.hollow {
                w.add(t.clone());
                continue;
            }
            let first = |names: [&str; 2]| names.iter().map(|k| id(&t.j[*k])).find(|i| *i != 0);
            let prefab = first(["m_PrefabInstance", "m_PrefabInternal"]);
            let source = first(["m_CorrespondingSourceObject", "m_PrefabParentObject"]);
            if let (Some(prefab), Some(source)) = (prefab, source)
                && mix(prefab, source) != t.id
            {
                w.same.insert(t.id, mix(prefab, source));
            }
        }
        for t in file.iter().filter(|t| t.class == PREFAB && !t.hollow) {
            let source = ["m_SourcePrefab", "m_ParentPrefab"].map(|k| &t.j[k]);
            // Ohne Quelle beschreibt es die Datei selbst, so war es früher
            let Some(source) = source.into_iter().find(|s| s["guid"].is_string()) else { continue };
            let changes = t.j["m_Modification"]["m_Modifications"].as_array().map_or(&[][..], |a| a);
            let named = changes.iter().find(|c| c["propertyPath"] == "m_Name").and_then(|c| c["value"].as_str());
            let Some(way) = self.way(source) else {
                let what = "The prefab or model behind these things is not in the project";
                self.stage.lose(what, named.unwrap_or("one without a name"));
                continue;
            };
            let prefab = way.extension().is_some_and(|e| e.eq_ignore_ascii_case("prefab"));
            let inner = if prefab { self.load(&way, deep + 1)? } else { self.parts(&way) };
            let Some(inner) = inner else { continue };
            self.count += 1 + inner.order.len();
            ensure!(self.count < MOST, "the scene has more than {MOST} parts. Split it");
            let mut inner = inner.shift(t.id);
            change(&mut inner, t, changes);
            w.order.append(&mut inner.order);
            w.things.extend(inner.things);
            w.same.extend(inner.same);
        }
        Ok(Some(w))
    }
}
/// Was die Szene an einem Prefab ändert
fn change(w: &mut World, prefab: &Thing, changes: &[Value]) {
    let tops = w.tops();
    let target = |w: &World, c: &Value| w.real(mix(prefab.id, id(c)));
    // Von manchen Modellen sind die Nummern nicht bekannt. Verschoben wird fast immer nur der oberste Knoten
    let moved = changes.iter().filter(|c| c["propertyPath"] == "m_LocalPosition.x");
    let moved: HashSet<i64> = moved.map(|c| target(w, &c["target"])).collect();
    let lost: Vec<i64> = moved.iter().copied().filter(|m| !w.things.contains_key(m)).collect();
    if let ([lost], [top]) = (&lost[..], &tops[..])
        && !moved.contains(top)
    {
        w.same.insert(*lost, *top);
    }
    for c in changes {
        let at = target(w, &c["target"]);
        let (Some(t), Some(way)) = (w.things.get_mut(&at), c["propertyPath"].as_str()) else { continue };
        let to = if id(&c["objectReference"]) != 0 { &c["objectReference"] } else { &c["value"] };
        set(&mut t.j, way, to.clone());
    }
    let more = &prefab.j["m_Modification"];
    let list = |k: &str| more[k].as_array().map_or(&[][..], |a| a);
    for c in list("m_RemovedComponents") {
        let at = target(w, c);
        w.things.remove(&at);
    }
    for c in list("m_RemovedGameObjects") {
        let at = target(w, c);
        if let Some(t) = w.things.get_mut(&at) {
            set(&mut t.j, "m_IsActive", json!("0"));
        }
    }
    let up = id(&more["m_TransformParent"]);
    for t in tops {
        if let Some(t) = w.things.get_mut(&t) {
            t.j["m_Father"] = json!({"fileID": up.to_string()});
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_value_far_inside_changes() {
        let mut j = json!({"m_LocalPosition": {"x": "1", "y": "2"}});
        set(&mut j, "m_LocalPosition.x", json!("5"));
        set(&mut j, "m_Materials.Array.data[1]", json!({"fileID": "7"}));
        set(&mut j, "m_Materials.Array.size", json!("9"));
        set(&mut j, "m_List.Array.data[4000000000]", json!("9"));
        assert_eq!((&j["m_LocalPosition"]["x"], &j["m_LocalPosition"]["y"]), (&json!("5"), &json!("2")));
        assert_eq!((j["m_Materials"].as_array().unwrap().len(), id(&j["m_Materials"][1])), (2, 7));
        links(&mut j, 5);
        assert_eq!(id(&j["m_Materials"][1]), 2);
    }
}
