use super::Project;
use crate::{
    Item, Kind, RowId, ThingId, ThingKind, Value, schema,
    text::{Block, Path},
};
use serde::Serialize;
use skald_core::scene::Column;

#[derive(Clone, Debug, PartialEq)]
pub struct Info {
    pub id: ThingId,
    pub kind: Kind,
    pub key: String,
    pub file: String,
    pub line: u32,
    pub name: String,
    pub group: String,
    pub label: String,
    pub rows: usize,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sort<'p> {
    pub kind: Kind,
    pub key: &'p str,
    pub file: &'p str,
}
impl Serialize for Info {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut v = crate::json!({
            "id": self.id, "kind": self.key, "file": self.file, "line": self.line, "label": self.label,
        });
        for (k, t) in [("name", &self.name), ("group", &self.group)] {
            if !t.is_empty() {
                v[k] = t.as_str().into();
            }
        }
        if self.kind == Kind::Thing(ThingKind::Place) {
            v["rows"] = self.rows.into();
        }
        v.serialize(s)
    }
}

impl Project {
    pub fn files(&self) -> impl Iterator<Item = &str> {
        self.files.iter().filter(|f| !f.1.is_gone()).map(|f| f.0.as_str())
    }
    pub fn has(&self, file: &str) -> bool {
        self.files.get(file).map_or_else(|| self.place(file).is_file(), |f| !f.is_gone())
    }
    pub fn scene_files(&self, scene: &str) -> Vec<String> {
        let (main, dir) = (format!("scenes/{scene}.toml"), format!("scenes/{scene}/"));
        let rest = self.files().filter(|f| f.starts_with(&dir)).map(String::from);
        self.files.contains_key(&main).then_some(main).into_iter().chain(rest).collect()
    }
    pub fn text(&self, file: &str) -> Option<String> {
        self.files.get(file).map(|f| f.text())
    }
    pub fn things(&self, file: &str) -> Vec<ThingId> {
        let b = self.files.get(file).map(|f| f.blocks.as_slice()).unwrap_or_default();
        b.iter().filter(|b| b.is_thing()).map(|b| b.id).collect()
    }
    pub fn scene(&self, scene: &str) -> Vec<ThingId> {
        self.scene_files(scene).iter().flat_map(|f| self.things(f)).collect()
    }
    pub fn root(&self, file: &str) -> Option<ThingId> {
        self.files.get(file)?.blocks.first().map(|b| b.id)
    }
    pub fn table(&self, file: &str, key: &str) -> Option<ThingId> {
        self.files.get(file)?.blocks.iter().find(|b| b.key == key && b.is_thing()).map(|b| b.id)
    }
    pub fn find(&self, scene: &str, name: &str) -> Option<ThingId> {
        self.scene(scene).into_iter().find(|id| self.block(*id).is_some_and(|b| text(b, "name") == name))
    }
    pub fn exists(&self, i: impl Into<Item>) -> bool {
        let i = i.into();
        if i.is_part() {
            return self.object_at(i).is_some();
        }
        self.block(i.thing).is_some_and(|b| i.row.is_none_or(|r| b.rows().is_some_and(|x| x.get(r).is_some())))
    }
    pub fn info(&self, id: ThingId) -> Option<Info> {
        let (file, i) = self.at(id)?;
        Some(info(file, &self.files[file].blocks[i], self.first_line(file, i)))
    }
    pub fn sort(&self, id: ThingId) -> Option<Sort<'_>> {
        let (file, i) = self.at(id)?;
        let b = &self.files[file].blocks[i];
        Some(Sort { kind: kind_in(file, b), key: &b.key, file })
    }
    pub fn list(&self, file: &str) -> Vec<Info> {
        let Some(f) = self.files.get(file) else { return vec![] };
        let mut line = 0;
        let mut one = |b: &Block| {
            let first = line;
            line += b.lines();
            b.is_thing().then(|| info(file, b, first))
        };
        f.blocks.iter().filter_map(|b| one(b)).collect()
    }
    pub fn line(&self, i: impl Into<Item>) -> Option<u32> {
        let i = i.into();
        let (file, at) = self.at(i.thing)?;
        let b = self.block(i.thing)?;
        let inside = match i.row {
            Some(r) => b.above_rows() + b.rows()?.index(r)?,
            None => b.above(),
        };
        Some((self.first_line(file, at) + inside + 1) as u32)
    }
    pub fn get(&self, i: impl Into<Item>, path: &str) -> Option<Value> {
        let i = i.into();
        if i.is_part() {
            return self.part_written(i, path);
        }
        let b = self.block(i.thing)?;
        if let Some(r) = i.row {
            return super::rows::get(b, r, path);
        }
        let mut v = b.values();
        for p in Path::parse(path).ok()?.parts() {
            v = match v {
                Value::Array(a) => a.get(p.parse::<usize>().ok()?)?,
                v => v.get(p)?,
            };
        }
        Some(v.clone())
    }
    pub fn value(&self, i: impl Into<Item>, path: &str) -> Option<Value> {
        let i = i.into();
        if let Some(value) = self.object_value(i, path) {
            return Some(value);
        }
        let of = |(file, n): (&str, usize)| {
            let b = self.files[file].blocks.get(n).filter(|_| !beside(file))?;
            schema::default(kind(b), &b.key, path)
        };
        self.get(i, path).or_else(|| self.get(i.thing, path)).or_else(|| of(self.at(i.thing)?))
    }
    pub fn values(&self, id: ThingId) -> Option<&Value> {
        self.block(id).map(|b| b.values())
    }
    pub fn typed<T: serde::de::DeserializeOwned>(&self, id: ThingId) -> anyhow::Result<T> {
        let mut v = self.values(id).cloned().unwrap_or_default();
        let own = matches!(self.block(id).map(|b| b.key.as_str()), Some("entity" | "water" | "prefab"));
        if let Some(o) = v.as_object_mut() {
            o.remove("group");
            if !own {
                o.remove("name");
            }
        }
        Ok(serde_json::from_value(v)?)
    }
    pub fn rows(&self, id: ThingId) -> Vec<RowId> {
        self.block(id).and_then(|b| b.rows()).map(|r| r.rows().map(|l| l.id).collect()).unwrap_or_default()
    }
    pub fn columns(&self, id: ThingId) -> Vec<Column> {
        self.block(id).map(|b| super::rows::columns(b)).unwrap_or_default()
    }
}
pub(super) fn text<'b>(b: &'b Block, k: &str) -> &'b str {
    b.values().get(k).and_then(|v| v.as_str()).unwrap_or_default()
}
pub(super) fn kind(b: &Block) -> Kind {
    match ThingKind::from_key(&b.key) {
        _ if b.key.is_empty() => Kind::Root,
        Some(k) if b.list => Kind::Thing(k),
        _ => Kind::Table,
    }
}
fn beside(file: &str) -> bool {
    file.starts_with("lands/") || file.starts_with("tracks/")
}
fn kind_in(file: &str, b: &Block) -> Kind {
    match kind(b) {
        Kind::Thing(_) if beside(file) => Kind::Table,
        k => k,
    }
}
pub(super) fn label(file: &str, b: &Block) -> String {
    let one = b.values().get("models").and_then(|m| m.get(0)).and_then(|m| m.as_str());
    let image = b.values().get("sprite").and_then(|s| s.get("image")).and_then(|t| t.as_str());
    let kinds = ["name", "model", "character", "prefab", "scene"].iter().map(|k| text(b, k)).find(|t| !t.is_empty());
    match (kind_in(file, b), kinds.or(one).or(image)) {
        (Kind::Thing(_), Some(t)) => t.into(),
        (Kind::Root, _) => file.rsplit('/').next().unwrap_or(file).into(),
        (Kind::Thing(_), None) => first_model(b).map_or_else(|| b.key.clone(), |m| format!("{m} …")),
        (Kind::Table, Some(t)) if b.list => t.into(),
        _ => b.key.clone(),
    }
}
fn info(file: &str, b: &Block, first: usize) -> Info {
    Info {
        id: b.id,
        kind: kind_in(file, b),
        key: b.key.clone(),
        file: file.into(),
        line: (first + if b.key.is_empty() { 0 } else { b.above() } + 1) as u32,
        name: text(b, "name").into(),
        group: text(b, "group").into(),
        label: label(file, b),
        rows: b.rows().map_or(0, |r| r.rows().count()),
    }
}
fn first_model(b: &Block) -> Option<String> {
    let at = text(b, "columns").split_whitespace().position(|c| c == "model")?;
    b.rows()?.rows().find_map(|l| l.words().nth(at)).map(String::from)
}
