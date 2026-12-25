//! Aus der Liste der Dinge die Zeilen des Baums machen. Gerechnet wird nur, wenn sich etwas geändert hat.
use super::{
    filter::{Filter, Seen},
    words::{Words, describe},
};
use crate::{beside, editor::Cx, theme::icons};
use egui::Color32;
use serde::{Deserialize, Serialize};
use skald_edit::{Info, Item, Kind, ThingId, ThingKind};
use std::collections::{BTreeMap, BTreeSet, HashSet};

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
    /// Farbe des Zeichens, z. B. die eines Lichts
    pub tint: Option<Color32>,
    /// Ordner: sein Weg. Sonst der Schlüssel, unter dem Zeilen aufklappen
    pub path: String,
    /// `None`: lässt sich nicht aufklappen
    pub open: Option<bool>,
}
/// Ordner für die Teildateien der Szene, anfangs zu
const FILES: &str = "Files";

/// Stand des Textes, Suche, Ordnung, Klicks, Szene und, wenn danach gefragt ist, der der Auswahl
type Key = (u64, String, Sort, usize, String, u64);

#[derive(Default)]
pub struct Model {
    pub nodes: Vec<Node>,
    pub search: String,
    pub open: BTreeSet<String>,
    /// Zugeklappte Ordner. Anders als Dinge mit Zeilen stehen Ordner anfangs offen
    pub shut: BTreeSet<String>,
    pub sort: Sort,
    key: Option<Key>,
    touched: usize,
    /// Alles, auch Zugeklapptes: Weg des Ordners und Ding
    all: Vec<(String, Item)>,
    /// Alle Ordner der Szene, auch die in zugeklappten
    folders: BTreeSet<String>,
}
/// Ab so vielen Zeilen wartet der Baum, bis die Maus loslässt
const LARGE: usize = 2000;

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
        let filter = Filter::read(&self.search);
        let s = &cx.ed.select;
        // Nur wer nach Auswahl oder Auge fragt, muss bei jedem Klick neu suchen
        let state = if filter.of_state() {
            s.revision() * 1_000_003 + (s.hidden.len() * 1009 + s.locked.len() * 31 + cx.ed.review.list.len()) as u64
        } else {
            0
        };
        let key = (cx.ed.docs.stamp(), self.search.clone(), self.sort, self.touched, scene, state);
        if self.key.as_ref() == Some(&key) {
            return;
        }
        // Beim Ziehen ändert jedes Bild den Text, aber kaum je eine Zeile hier
        let same = |k: &Key| (&k.1, k.2, k.3, &k.4, k.5) == (&key.1, key.2, key.3, &key.4, key.5);
        if cx.ed.docs.p.is_open() && self.nodes.len() > LARGE && self.key.as_ref().is_some_and(same) {
            return;
        }
        self.key = Some(key);
        let list = cx.ed.docs.list();
        let chosen: HashSet<ThingId> = cx.ed.select.items().iter().map(|i| i.thing).collect();
        let mut root = Folder::default();
        self.all.clear();
        for (k, i) in list.iter().enumerate() {
            let seen = Seen {
                info: i,
                values: cx.ed.docs.p.values(i.id),
                selected: chosen.contains(&i.id),
                hidden: cx.ed.select.hidden.contains(&i.id),
                locked: cx.ed.select.locked.contains(&i.id),
                agent: cx.ed.review.has(i.id),
            };
            if filter.fits(&seen) {
                let path = self.folder(i);
                let mut f = &mut root;
                for p in split(&path, self.sort) {
                    f = f.sub.entry(p.into()).or_default();
                }
                f.things.push(k);
                self.all.push((path, i.id.into()));
            }
        }
        self.folders = folders(&self.all, self.sort);
        self.nodes.clear();
        self.walk(cx, &list, &root, "", 0);
    }
    fn folder(&self, i: &Info) -> String {
        match (self.sort, i.kind) {
            (Sort::Files, _) => i.file.clone(),
            _ if beside::is(i) => beside::folder(i).unwrap_or_default().into(),
            (_, Kind::Table) if i.key == "layer" => "Layers".into(),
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
                tint: None,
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
        let Words { title, icon, more, tint } = describe(i, v);
        self.nodes.push(Node { what: What::Thing(i.id.into(), false), depth, title, more, icon, tint, path, open });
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
                    tint: None,
                    path: String::new(),
                    open: None,
                });
            }
        }
    }
    fn unfolded(&self, path: &str) -> bool {
        if late(path) { self.open.contains(path) } else { !self.shut.contains(path) }
    }
    pub fn all_shut(&self) -> bool {
        !self.folders.is_empty() && self.folders.iter().all(|f| !self.unfolded(f))
    }
    /// Alle Ordner zu (und die Zeilen in ihnen), oder alle auf
    pub fn fold_all(&mut self, shut: bool) {
        self.open.clear();
        let (closed, others): (BTreeSet<_>, BTreeSet<_>) = self.folders.iter().cloned().partition(|f| late(f));
        self.shut = if shut { others } else { BTreeSet::new() };
        if !shut {
            self.open = closed;
        }
        self.touched += 1;
    }
    pub fn fold(&mut self, path: &str) {
        let set = if path.starts_with('#') || late(path) { &mut self.open } else { &mut self.shut };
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
            if late(&at) {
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
fn folders(things: &[(String, Item)], sort: Sort) -> BTreeSet<String> {
    let mut all = BTreeSet::new();
    let mut last = "";
    for (path, _) in things {
        // Nachbarn liegen meist im selben Ordner
        if path == last {
            continue;
        }
        last = path;
        let mut at = String::new();
        for p in split(path, sort) {
            at = if at.is_empty() { p.into() } else { format!("{at}/{p}") };
            all.insert(at.clone());
        }
    }
    all
}
/// Anfangs zu
fn late(path: &str) -> bool {
    path == FILES || beside::late(path)
}
/// Eine Datei ist eine Stufe, nicht mehrere
fn split(path: &str, s: Sort) -> Vec<&str> {
    match s {
        _ if path.is_empty() => vec![],
        Sort::Files => vec![path],
        _ => path.split('/').filter(|p| !p.is_empty()).collect(),
    }
}
fn plural(k: ThingKind) -> &'static str {
    match k {
        ThingKind::Object => "Objects",
        ThingKind::Entity => "Things",
        ThingKind::Place => "Rows of things",
        ThingKind::Prefab => "Prefabs",
        ThingKind::Scatter => "Scatter",
        ThingKind::Light => "Lights",
        ThingKind::Water => "Water",
        ThingKind::Mist => "Mist",
        ThingKind::Decal => "Decals",
        ThingKind::Indoor => "Rooms",
        ThingKind::Joint => "Joints",
        ThingKind::Rope => "Ropes",
        ThingKind::Cloth => "Cloths",
        ThingKind::Volume => "Volumes",
        ThingKind::Vehicle => "Vehicles",
        ThingKind::Zone => "Zones",
    }
}
