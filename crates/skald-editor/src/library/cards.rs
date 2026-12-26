use super::{Entry, LIKE, Library, index::Row, packs};
use crate::{asset::AssetKind, editor::Editor, fuzzy, theme::icons};
use serde::{Deserialize, Serialize};
use skald_edit::Shelf;
use std::collections::BTreeSet;

pub const PATH: &str = "file:";

#[derive(Clone, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Spot {
    #[default]
    All,
    Kind(AssetKind),
    Folder(String),
    Pack(String),
}

#[derive(Clone, Debug)]
pub struct Card {
    pub name: String,
    pub path: Option<String>,
    pub folder: bool,
    pub bytes: u64,
    pub entry: Option<Entry>,
}
impl Card {
    pub fn thing(e: &Entry) -> Self {
        Self { name: e.asset.name.clone(), path: e.path.clone(), folder: false, bytes: e.bytes, entry: Some(e.clone()) }
    }
    pub fn file(path: &str, bytes: u64, entry: Option<&Entry>) -> Self {
        Self { name: last(path).into(), path: Some(path.into()), folder: false, bytes, entry: entry.cloned() }
    }
    pub fn folder(path: &str) -> Self {
        Self { folder: true, ..Self::file(path, 0, None) }
    }
    pub fn key(&self) -> String {
        match (&self.path, &self.entry) {
            (Some(p), _) => p.clone(),
            (_, Some(e)) => format!("{}:{}", e.asset.kind.title(), e.asset.name),
            _ => self.name.clone(),
        }
    }
    pub fn pack(&self) -> Option<&str> {
        let whose = self.entry.as_ref().and_then(|e| e.pack.as_deref());
        whose.or_else(|| packs::of(self.path.as_deref()?))
    }
    pub fn fixed(&self) -> bool {
        self.pack().is_some() || self.path.as_deref().is_some_and(packs::holds)
    }
    pub fn icon(&self) -> &'static str {
        match (&self.entry, self.path.as_deref()) {
            _ if self.folder => icons::FOLDER,
            (Some(e), _) => e.asset.kind.icon(),
            (_, Some(p)) => icon(p),
            _ => icons::FILE,
        }
    }
}
pub fn last(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}
pub fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |p| p.0)
}
pub fn join(dir: &str, name: &str) -> String {
    if dir.is_empty() { name.into() } else { format!("{dir}/{name}") }
}
fn icon(path: &str) -> &'static str {
    match path.rsplit_once('.').map_or("", |p| p.1) {
        "luau" | "slang" => icons::FILE_CODE,
        "talk" => icons::CHATS,
        "toml" if Shelf::title_of(path) == "scene" => icons::FILM_SLATE,
        "toml" => crate::data::icon(path),
        "png" | "jpg" | "hdr" | "ase" | "aseprite" => icons::IMAGE,
        "wav" | "ogg" | "opus" | "flac" | "mp3" => icons::FILE_AUDIO,
        "md" | "txt" => icons::FILE_TEXT,
        _ => icons::FILE,
    }
}

pub fn find(ed: &mut Editor, spot: &Spot, search: &str) -> Vec<Card> {
    let search = search.trim();
    let kind = if let Spot::Kind(k) = spot { Some(*k) } else { None };
    if let Some(name) = search.strip_prefix(LIKE) {
        return similar(&mut ed.library, name.trim(), kind).iter().map(Card::thing).collect();
    }
    if let Some(part) = search.strip_prefix(PATH) {
        let part = part.trim().to_lowercase();
        return files(ed, "", |path| path.to_lowercase().contains(&part).then_some(0));
    }
    match spot {
        Spot::Folder(dir) if search.is_empty() => inside(ed, dir),
        Spot::Folder(dir) => files(ed, dir, |path| fuzzy::score(search, last(path))),
        Spot::Pack(name) => packed(&ed.library, name, search),
        _ => {
            let mut all = things(&ed.library, kind, search);
            if kind.is_none() && !search.is_empty() {
                let rest = files(ed, "", |path| fuzzy::score(search, last(path)));
                all.extend(rest.into_iter().filter(|c| c.entry.is_none()));
            }
            all
        }
    }
}
fn things(l: &Library, kind: Option<AssetKind>, search: &str) -> Vec<Card> {
    let kinds = l.all.iter().filter(|(k, _)| kind.is_none_or(|o| o == **k));
    let all = kinds.flat_map(|(_, m)| m.values());
    let mut hits: Vec<(i32, &Entry)> = all.filter_map(|e| Some((fuzzy::score(search, &e.asset.name)?, e))).collect();
    hits.sort_by_key(|(s, e)| (-s, !e.own));
    hits.into_iter().map(|(_, e)| Card::thing(e)).collect()
}
fn packed(l: &Library, name: &str, search: &str) -> Vec<Card> {
    let things = l.all.values().flat_map(|m| m.values()).filter(|e| e.pack.as_deref() == Some(name));
    let files = l.packs.iter().filter(|p| p.name == name).flat_map(|p| &p.files);
    let files = files.filter(|r| l.at(&r.path).is_none() && packs::stands_alone(&r.path));
    let all = things.map(Card::thing).chain(files.map(|r| Card::file(&r.path, r.bytes, None)));
    let mut hits: Vec<(i32, Card)> = all.filter_map(|c| Some((fuzzy::score(search, &c.name)?, c))).collect();
    if !search.is_empty() {
        hits.sort_by_key(|h| -h.0);
    }
    hits.into_iter().map(|h| h.1).collect()
}
struct News {
    new: Vec<String>,
    gone: BTreeSet<String>,
}
fn news(ed: &Editor) -> News {
    let (p, index) = (&ed.docs.p, &ed.library.desk.index);
    let (there, gone): (Vec<_>, Vec<_>) = p.unsaved_files().into_iter().partition(|f| p.has(f));
    News { new: there.into_iter().filter(|f| !index.has(f)).collect(), gone: gone.into_iter().collect() }
}
fn inside(ed: &Editor, dir: &str) -> Vec<Card> {
    let (l, news) = (&ed.library, news(ed));
    let mut all = vec![];
    if let Some(f) = l.desk.index.folder(dir) {
        all.extend(f.folders.iter().map(|f| Card::folder(f)));
        let there = f.files.iter().filter(|r| !news.gone.contains(&r.path));
        all.extend(there.map(|r| Card::file(&r.path, r.bytes, l.at(&r.path))));
    }
    all.extend(news.new.iter().filter(|f| parent(f) == dir).map(|f| Card::file(f, 0, l.at(f))));
    all
}
fn files(ed: &Editor, dir: &str, fits: impl Fn(&str) -> Option<i32>) -> Vec<Card> {
    let (l, news) = (&ed.library, news(ed));
    let below = |d: &str| dir.is_empty() || d.strip_prefix(dir).is_some_and(|r| r.is_empty() || r.starts_with('/'));
    let foreign = |d: &str| dir.is_empty() && packs::holds(d);
    let dirs = l.desk.index.all.iter().filter(|(d, _)| below(d) && !foreign(d));
    let there = dirs.flat_map(|(_, f)| &f.files).filter(|r| !news.gone.contains(&r.path));
    let new: Vec<Row> = news.new.iter().map(|f| Row { path: f.clone(), bytes: 0, stamp: 0 }).collect();
    let packed = l.packs.iter().filter(|_| dir.is_empty()).flat_map(|p| &p.files);
    let rows = there.chain(new.iter().filter(|r| below(parent(&r.path)))).chain(packed);
    let mut hits: Vec<(i32, &Row)> = rows.filter_map(|r| Some((fits(&r.path)?, r))).collect();
    hits.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.path.cmp(&b.1.path)));
    hits.into_iter().map(|(_, r)| Card::file(&r.path, r.bytes, l.at(&r.path))).collect()
}
fn similar(l: &mut Library, name: &str, kind: Option<AssetKind>) -> Vec<Entry> {
    let known = |k: &AssetKind| l.all.get(k).and_then(|m| m.get(name));
    let Some(to) = kind.iter().chain(&AssetKind::ALL).find_map(known).cloned() else { return vec![] };
    let all = l.all.get(&to.asset.kind).into_iter().flat_map(|m| m.values());
    let mut v: Vec<(f32, Entry)> = all.map(|e| (l.thumbs.distance(&to, e).unwrap_or(f32::MAX), e.clone())).collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v.into_iter().map(|e| e.1).collect()
}
