//! Grenzen für fremde Dateien. Wenige Bytes können Milliarden Dinge behaupten oder eine Kette aus Millionen Knoten
//! bilden. Was darüber liegt, ist kein Modell, und es fliegt hier heraus, bevor jemand Speicher dafür holt.
use super::{Doc, index};
use anyhow::{Result, ensure};
use serde_json::{Value, json};

/// Liste der Datei, größte Zahl der Einträge und wie sie in der Meldung heißt
const MOST: [(&str, usize, &str); 8] = [
    ("nodes", 200_000, "objects"),
    ("meshes", 100_000, "meshes"),
    ("materials", 10_000, "materials"),
    ("textures", 20_000, "textures"),
    ("images", 20_000, "pictures"),
    ("skins", 10_000, "skins"),
    ("scenes", 10_000, "scenes"),
    ("animations", 10_000, "animations"),
];
/// So viele Knoten dürfen untereinander hängen
pub(super) const DEEP: usize = 1000;
/// Formziele eines Netzes. Gesichter haben um die 50, große Körper einige hundert
pub(crate) const SHAPES: usize = 1024;
/// So lang darf ein Name sein, in Zeichen
const NAME: usize = 120;

impl Doc {
    /// Prüft Mengen und Tiefen und macht Namen druckbar
    pub(crate) fn guard(&mut self) -> Result<()> {
        for (list, most, name) in MOST {
            let n = self.list(list).len();
            ensure!(n <= most, "it has {n} {name}, more than {most} are not possible. Split the file");
        }
        for (i, m) in self.list("meshes").iter().enumerate() {
            let parts = m["primitives"].as_array().map_or(&[][..], |a| a);
            let shapes = parts.iter().filter_map(|p| p["targets"].as_array()).map(Vec::len).max().unwrap_or(0);
            ensure!(shapes <= SHAPES, "mesh {i} has {shapes} shapes, more than {SHAPES} are not possible");
        }
        self.depth()?;
        self.names();
        Ok(())
    }
    fn depth(&self) -> Result<()> {
        let all = self.list("nodes");
        let mut seen = vec![false; all.len()];
        let mut todo: Vec<(usize, usize)> = self.roots().into_iter().map(|r| (r, 1)).collect();
        while let Some((i, deep)) = todo.pop() {
            if seen.get(i).copied().unwrap_or(true) {
                continue;
            }
            seen[i] = true;
            ensure!(deep <= DEEP, "more than {DEEP} objects hang below each other. The file is damaged");
            let children = all[i]["children"].as_array().map_or(&[][..], |a| a);
            todo.extend(children.iter().filter_map(index).map(|c| (c, deep + 1)));
        }
        Ok(())
    }
    /// Namen stehen später in Meldungen und in Kommentaren. Steuerzeichen könnten dort etwas auslösen
    fn names(&mut self) {
        for list in ["nodes", "meshes", "materials", "images", "skins", "scenes", "animations", "cameras"] {
            for x in self.j[list].as_array_mut().into_iter().flatten() {
                clean(x.get_mut("name"));
            }
        }
        for m in self.j["meshes"].as_array_mut().into_iter().flatten() {
            lift(m);
            let names = m.get_mut("extras").and_then(|e| e.get_mut("targetNames")).and_then(Value::as_array_mut);
            names.into_iter().flatten().for_each(|n| clean(Some(n)));
        }
        let lamps = self.j.pointer_mut("/extensions/KHR_lights_punctual/lights").and_then(Value::as_array_mut);
        lamps.into_iter().flatten().for_each(|l| clean(l.get_mut("name")));
    }
}
/// Ältere Programme, vor allem für VRM 0, schreiben die Namen der Formziele zum Netzteil statt zum Netz
fn lift(m: &mut Value) {
    if m["extras"]["targetNames"].is_array() {
        return;
    }
    let found = m["primitives"].as_array().into_iter().flatten().find_map(|p| {
        let own = &p["extras"]["targetNames"];
        if own.is_array() {
            return Some(own.clone());
        }
        let each: Vec<Value> = p["targets"].as_array()?.iter().map(|t| t["extra"]["name"].clone()).collect();
        each.iter().any(Value::is_string).then_some(Value::Array(each))
    });
    let (Some(names), Some(m)) = (found, m.as_object_mut()) else { return };
    if let Some(x) = m.entry("extras").or_insert_with(|| json!({})).as_object_mut() {
        x.insert("targetNames".into(), names);
    }
}
fn clean(v: Option<&mut Value>) {
    let Some(Value::String(s)) = v else { return };
    if s.chars().any(char::is_control) || s.len() > NAME {
        *s = s.chars().take(NAME).map(|c| if c.is_control() { ' ' } else { c }).collect();
    }
}
