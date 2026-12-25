use super::{
    Entry, Outline, Stage,
    outline::{is_below, parent},
    spot::World,
    values::{own_field, usual},
};
use crate::{Value, json, project::Project};
use anyhow::{Result, bail};
use serde_json::Map;
use skald_core::scene::object::{look, own};

impl Project {
    pub(crate) fn list_objects(
        &self,
        outline: &Outline,
        what: Option<&str>,
        depth: Option<usize>,
        full: bool,
    ) -> Result<Vec<Value>> {
        let level = |path: &str| if path.is_empty() { 0 } else { path.split('/').count() };
        let all = &outline.all;
        let shown: Vec<usize> = match what {
            Some(what) => {
                let hits = outline.find(self, what)?;
                let deep = depth.unwrap_or(0);
                let near = |e: &Entry, h: &Entry| is_below(&e.path, &h.path) && level(&e.path) <= level(&h.path) + deep;
                let fits = |i: &usize| hits.contains(i) || deep > 0 && hits.iter().any(|h| near(&all[*i], &all[*h]));
                (0..all.len()).filter(fits).collect()
            }
            None => {
                let fits = |e: &Entry| (full || !self.is_part(e)) && depth.is_none_or(|d| level(&e.path) <= d);
                (0..all.len()).filter(|i| fits(&all[*i])).collect()
            }
        };
        let mut parts = vec![0; all.len()];
        for entry in all.iter().filter(|e| self.is_part(e)) {
            if let Some(i) = self.holder(outline, parent(&entry.path)).and_then(|h| outline.at(&h.path)) {
                parts[i] += 1;
            }
        }
        let row = |i: usize| {
            let entry = &all[i];
            let full = self.full(entry);
            let words: Vec<&String> = full.components.keys().collect();
            let mut row = json!({ "path": entry.shown(), "components": words });
            let (file, line) = self.written_at(entry);
            (row["file"], row["line"]) = (json!(file), json!(line));
            let off = full.own.get("active") == Some(&json!(false));
            let more = [
                ("prefab", entry.prefab.as_ref().map(|p| json!(p))),
                ("parts", Some(json!(parts[i])).filter(|_| parts[i] > 0)),
                ("active", off.then_some(json!(false))),
                ("lost", entry.lost.then_some(json!(true))),
            ];
            more.into_iter().filter_map(|(k, v)| Some((k, v?))).for_each(|(k, v)| row[k] = v);
            row
        };
        Ok(shown.into_iter().map(row).collect())
    }
    fn written_at(&self, entry: &Entry) -> (String, u32) {
        let own = entry.own().is_some();
        let layer = if own { entry.layers.first() } else { entry.layers.last() };
        layer.and_then(|l| self.stands_at(l.id)).unwrap_or_default()
    }
    pub(crate) fn get_objects(
        &self,
        outline: &Outline,
        what: &str,
        key: Option<&str>,
        world: bool,
    ) -> Result<Vec<Value>> {
        let hits = outline.find(self, what)?;
        let alone = hits.len() == 1;
        let mut out = vec![];
        for i in hits {
            let entry = &outline.all[i];
            let Some(key) = key else {
                out.push(self.whole(outline, i));
                continue;
            };
            let way = self.way(key)?;
            let full = self.full(entry);
            if own_field(&way[0]).is_none() && !full.components.contains_key(&way[0]) {
                if alone {
                    bail!("'{}' has no {}", entry.shown(), way[0]);
                }
                continue;
            }
            let place = self.world(outline, Some(i)).stand.values().into_iter().find(|p| world && *key == *p.0);
            let written = full.get(&way);
            let value = place.map(|p| p.1).or_else(|| written.clone()).or_else(|| usual(&self.components, &way));
            let mut row = json!({ "path": entry.shown(), "key": key, "value": value });
            match self.source_of(entry, &way).filter(|_| written.is_some()) {
                Some(from) => row["from"] = json!(from),
                None => row["default"] = json!(true),
            }
            out.push(row);
        }
        Ok(out)
    }
    fn whole(&self, outline: &Outline, i: usize) -> Value {
        let entry = &outline.all[i];
        let full = self.full(entry);
        let (mut values, mut defaults, mut from) = (Map::new(), vec![], Map::new());
        let mut told = |way: &[&str], value: Option<&Value>, default: Option<&Value>| {
            let Some(shown) = value.or(default) else { return };
            let table = match way {
                [_, _] => values.entry(way[0]).or_insert_with(|| json!({})).as_object_mut(),
                _ => Some(&mut values),
            };
            if let (Some(table), Some(key)) = (table, way.last()) {
                table.insert(key.to_string(), shown.clone());
            }
            let path: Vec<String> = way.iter().map(|w| w.to_string()).collect();
            match self.source_of(entry, &path).filter(|_| value.is_some()) {
                Some(place) => drop(from.insert(way.join("."), json!(place))),
                None => defaults.push(way.join(".")),
            }
        };
        for field in own().fields.iter().chain(&look().fields) {
            let shown = full.own.get(&field.name).is_some() || own().field(&field.name).is_some();
            told(&[&field.name], full.own.get(&field.name), field.default.as_ref().filter(|_| shown));
        }
        let on = json!(true);
        for (word, stated) in &full.components {
            let fields = self.components.find(word).map(|c| c.fields.as_slice()).unwrap_or_default();
            told(&[word, "active"], stated.get("active"), Some(&on));
            for field in fields {
                told(&[word, &field.name], stated.get(&field.name), field.default.as_ref());
            }
        }
        let table =
            |place: [(&str, Value); 3]| Value::Object(place.map(|(k, v)| (k.to_string(), v)).into_iter().collect());
        let World { stand, carried, ground } = self.world(outline, Some(i));
        let written = entry.layers.first().and_then(|l| self.layer(l)).cloned();
        let (file, line) = self.written_at(entry);
        let mut out = json!({
            "path": entry.shown(), "file": file, "line": line, "written": written.unwrap_or_else(|| json!({})),
            "values": values, "defaults": defaults, "from": from,
            "local": table(super::spot::Stand::of(&full).values()), "world": table(stand.values()),
        });
        if let Some(prefab) = &entry.prefab {
            out["prefab"] = json!(prefab);
        }
        if carried || ground {
            out["unsure"] = json!("the terrain or the figure that carries it is not counted in world");
        }
        out
    }
    pub(super) fn source_of(&self, entry: &Entry, way: &[String]) -> Option<String> {
        entry.layers.iter().find_map(|layer| {
            self.full_of(std::slice::from_ref(layer)).get(way)?;
            let (file, nr) = self.at(layer.id)?;
            let block = &self.files[file].blocks[nr];
            let front = if layer.part.is_empty() { vec![] } else { vec!["set".to_string(), layer.part.clone()] };
            let way = [&front[..], way].concat();
            Some(format!("{file}:{}", self.first_line(file, nr) + block.line_of(&way) + 1))
        })
    }
    pub(crate) fn hints(&self, stage: &Stage) -> Vec<String> {
        self.needs_upgrade(stage).into_iter().collect()
    }
}
