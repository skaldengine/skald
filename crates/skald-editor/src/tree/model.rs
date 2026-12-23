//! Aus der Liste der Dinge die Zeilen des Baums machen. Gerechnet wird nur, wenn sich etwas geändert hat.
use crate::{editor::Cx, fuzzy, theme::icons};
use serde::{Deserialize, Serialize};
use skald_edit::{Info, Item, Kind, ThingKind, Value};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
pub enum Sort {
    #[default]
    Groups,
    Files,
    Kinds,
}
#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Folder,
    /// Ding und ob es eine Zeile eines `[[place]]` ist
    Thing(Item, bool),
}
/// Eine Zeile
#[derive(Clone, Debug)]
pub struct Node {
    pub what: What,
    pub depth: u16,
    pub title: String,
    /// Klein dahinter: Modell, Anzahl
    pub more: String,
    pub icon: &'static str,
    /// Ordner: sein Weg. Sonst der Schlüssel, unter dem Zeilen aufklappen
    pub path: String,
    /// `None`: lässt sich nicht aufklappen
    pub open: Option<bool>,
}
/// Ordner für die Teildateien der Szene, anfangs zu
const FILES: &str = "Files";

#[derive(Default)]
pub struct Model {
    pub nodes: Vec<Node>,
    pub search: String,
    pub open: BTreeSet<String>,
    /// Zugeklappte Ordner. Anders als Dinge mit Zeilen stehen Ordner anfangs offen
    pub shut: BTreeSet<String>,
    pub sort: Sort,
    key: Option<(u64, String, Sort, usize, String)>,
    touched: usize,
    /// Alles, auch Zugeklapptes: Weg des Ordners und Ding
    all: Vec<(String, Item)>,
}
#[derive(Default)]
struct Folder {
    sub: BTreeMap<String, Folder>,
    things: Vec<usize>,
}
impl Folder {
    fn count(&self) -> usize {
        self.things.len() + self.sub.values().map(|f| f.count()).sum::<usize>()
    }
}

impl Model {
    pub fn refresh(&mut self, cx: &mut Cx) {
        let scene = cx.ed.docs.scene.clone();
        let key = (cx.ed.docs.p.revision(), self.search.clone(), self.sort, self.touched, scene.clone());
        if self.key.as_ref() == Some(&key) {
            return;
        }
        self.key = Some(key);
        let list = cx.ed.docs.list();
        let mut root = Folder::default();
        self.all.clear();
        for (k, i) in list.iter().enumerate() {
            if self.search.is_empty() || matches(&self.search, i, cx.ed.docs.p.values(i.id)) {
                let path = self.folder(i);
                let mut f = &mut root;
                for p in split(&path, self.sort) {
                    f = f.sub.entry(p.into()).or_default();
                }
                f.things.push(k);
                self.all.push((path, i.id.into()));
            }
        }
        self.nodes.clear();
        self.walk(cx, &list, &root, "", 0);
    }
    fn folder(&self, i: &Info) -> String {
        match (self.sort, i.kind) {
            (Sort::Files, _) => i.file.clone(),
            // Eine große Szene hat Dutzende Teildateien, sie sollen nicht im Weg stehen
            (_, Kind::Root) if i.file.matches('/').count() > 1 => FILES.into(),
            (_, Kind::Root | Kind::Table) => String::new(),
            (Sort::Groups, _) => i.group.clone(),
            (Sort::Kinds, Kind::Thing(k)) => plural(k).into(),
        }
    }
    fn walk(&mut self, cx: &Cx, list: &[Info], f: &Folder, path: &str, depth: u16) {
        // Was für die ganze Szene gilt, steht über den Ordnern
        let (head, rest): (Vec<usize>, Vec<usize>) =
            f.things.iter().copied().partition(|k| !matches!(list[*k].kind, Kind::Thing(_)));
        head.into_iter().for_each(|k| self.thing(cx, &list[k], depth));
        for (n, sub) in &f.sub {
            let path = if path.is_empty() { n.clone() } else { format!("{path}/{n}") };
            let open = !self.search.is_empty() || self.unfolded(&path);
            self.nodes.push(Node {
                what: What::Folder,
                depth,
                title: n.rsplit('/').next().unwrap_or(n).into(),
                more: sub.count().to_string(),
                icon: if open { icons::FOLDER_OPEN } else { icons::FOLDER },
                path: path.clone(),
                open: Some(open),
            });
            if open {
                self.walk(cx, list, sub, &path, depth + 1);
            }
        }
        rest.into_iter().for_each(|k| self.thing(cx, &list[k], depth));
    }
    fn thing(&mut self, cx: &Cx, i: &Info, depth: u16) {
        let v = cx.ed.docs.p.values(i.id);
        let path = format!("#{}", i.id.0);
        let open = (i.rows > 0).then(|| self.open.contains(&path));
        let (title, icon) = look(i, v);
        let more = match i.kind {
            Kind::Thing(ThingKind::Place) => format!("{} rows", i.rows),
            Kind::Thing(_) if i.name.is_empty() => String::new(),
            _ => text(v, "model").or(text(v, "prefab")).or(text(v, "character")).unwrap_or_default(),
        };
        self.nodes.push(Node { what: What::Thing(i.id.into(), false), depth, title, more, icon, path, open });
        if open == Some(true) {
            for (n, r) in cx.ed.docs.p.rows(i.id).into_iter().enumerate() {
                let item = Item::row(i.id, r);
                let model = cx.ed.docs.p.get(item, "model").and_then(|m| m.as_str().map(String::from));
                self.nodes.push(Node {
                    what: What::Thing(item, true),
                    depth: depth + 1,
                    title: format!("{} {}", model.unwrap_or_else(|| i.label.clone()), n + 1),
                    more: String::new(),
                    icon: icons::DOT_OUTLINE,
                    path: String::new(),
                    open: None,
                });
            }
        }
    }
    fn unfolded(&self, path: &str) -> bool {
        if path == FILES { self.open.contains(path) } else { !self.shut.contains(path) }
    }
    pub fn fold(&mut self, path: &str) {
        let set = if path.starts_with('#') || path == FILES { &mut self.open } else { &mut self.shut };
        if !set.remove(path) {
            set.insert(path.into());
        }
        self.touched += 1;
    }
    /// Alles in einem Ordner, auch in seinen Unterordnern
    pub fn inside(&self, path: &str) -> Vec<Item> {
        let deep = format!("{path}/");
        self.all.iter().filter(|(p, _)| p == path || p.starts_with(&deep)).map(|(_, i)| *i).collect()
    }
    pub fn position(&self, i: Item) -> Option<usize> {
        self.nodes.iter().position(|n| n.item() == Some(i))
    }
    /// Alles zwischen zwei Zeilen
    pub fn between(&self, a: Item, b: Item) -> Option<Vec<Item>> {
        let (a, b) = (self.position(a)?, self.position(b)?);
        let mut v: Vec<Item> = self.nodes[a.min(b)..=a.max(b)].iter().filter_map(|n| n.item()).collect();
        if a > b {
            v.reverse();
        }
        Some(v)
    }
    pub fn step(&self, at: Option<usize>, by: i32) -> Option<Item> {
        let things: Vec<(usize, Item)> =
            self.nodes.iter().enumerate().filter_map(|(k, n)| Some((k, n.item()?))).collect();
        let now = at.and_then(|a| things.iter().position(|t| t.0 == a));
        let to = now.map_or(0, |n| (n as i32 + by).clamp(0, things.len() as i32 - 1));
        things.get(to as usize).map(|t| t.1)
    }
    /// Ordner so weit aufklappen, dass man das Ding sieht. Rückgabe: seine Zeile
    pub fn reveal(&mut self, cx: &mut Cx, i: Item) -> Option<usize> {
        if let Some(k) = self.position(i) {
            return Some(k);
        }
        let path = self.all.iter().find(|(_, x)| x.thing == i.thing)?.0.clone();
        let mut at = String::new();
        for p in split(&path, self.sort) {
            at = if at.is_empty() { p.into() } else { format!("{at}/{p}") };
            self.shut.remove(&at);
            if at == FILES {
                self.open.insert(at.clone());
            }
        }
        if i.row.is_some() {
            self.open.insert(format!("#{}", i.thing.0));
        }
        self.touched += 1;
        self.refresh(cx);
        self.position(i)
    }
}
/// Eine Datei ist eine Stufe, nicht mehrere
fn split(path: &str, s: Sort) -> Vec<&str> {
    match s {
        _ if path.is_empty() => vec![],
        Sort::Files => vec![path],
        _ => path.split('/').filter(|p| !p.is_empty()).collect(),
    }
}
fn text(v: Option<&Value>, k: &str) -> Option<String> {
    v?.get(k)?.as_str().filter(|t| !t.is_empty()).map(String::from)
}
fn look(i: &Info, v: Option<&Value>) -> (String, &'static str) {
    let has = |k: &str| v.is_some_and(|v| v.get(k).is_some());
    match i.kind {
        Kind::Root => {
            (if i.file.matches('/').count() > 1 { i.file.clone() } else { "Scene".into() }, icons::FILM_SLATE)
        }
        Kind::Table => match i.key.as_str() {
            "env" => ("Environment".into(), icons::of_kind("env")),
            "camera" => ("Start camera".into(), icons::of_kind("camera")),
            "fire" => ("Fire".into(), icons::of_kind("fire")),
            k => (k.into(), icons::of_kind(k)),
        },
        Kind::Thing(ThingKind::Entity) if has("character") => (i.label.clone(), icons::of_kind("character")),
        Kind::Thing(ThingKind::Entity) if !has("model") && has("fire") => (label(i, "fire"), icons::of_kind("fire")),
        Kind::Thing(ThingKind::Entity) if !has("model") && has("light") => (label(i, "light"), icons::of_kind("light")),
        Kind::Thing(ThingKind::Entity) if !has("model") => (label(i, "wall"), icons::CUBE_TRANSPARENT),
        Kind::Thing(k) => (i.label.clone(), icons::of_kind(k.key())),
    }
}
fn label(i: &Info, else_: &str) -> String {
    if i.name.is_empty() { else_.into() } else { i.name.clone() }
}
fn plural(k: ThingKind) -> &'static str {
    match k {
        ThingKind::Entity => "Things",
        ThingKind::Place => "Rows of things",
        ThingKind::Prefab => "Prefabs",
        ThingKind::Scatter => "Scatter",
        ThingKind::Light => "Lights",
        ThingKind::Water => "Water",
        ThingKind::Mist => "Mist",
        ThingKind::Indoor => "Rooms",
        ThingKind::Joint => "Joints",
        ThingKind::Rope => "Ropes",
        ThingKind::Cloth => "Cloths",
        ThingKind::Volume => "Volumes",
        ThingKind::Vehicle => "Vehicles",
        ThingKind::Zone => "Zones",
    }
}
/// Jedes Wort muss vorkommen: im Namen, im Modell, in den Tags, in der Gruppe oder in der Art
fn matches(q: &str, i: &Info, v: Option<&Value>) -> bool {
    let tags = v.and_then(|v| v.get("tags")).and_then(|t| t.as_array());
    let tags: String = tags.into_iter().flatten().filter_map(|t| t.as_str()).collect::<Vec<_>>().join(" ");
    let model = text(v, "model").unwrap_or_default();
    let hay = format!("{} {} {} {} {tags} {model}", i.name, i.label, i.key, i.group).to_lowercase();
    q.to_lowercase().split_whitespace().all(|w| hay.contains(w)) || fuzzy::score(q, &i.label).is_some_and(|s| s > 40)
}
