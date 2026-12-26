use super::block::{Block, blocks};
use crate::text::{Page, plain, scan};
use std::collections::BTreeMap;

pub const THINGS: [&str; 15] = [
    "entity", "prefab", "place", "scatter", "light", "decal", "water", "mist", "zone", "indoor", "joint", "rope",
    "cloth", "volume", "vehicle",
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Object,
    Light,
    Copy,
    Place,
    Other,
}
impl Kind {
    pub fn of(block: &Block) -> Self {
        match block.word() {
            "entity" => Self::Object,
            "light" => Self::Light,
            "prefab" if block.entry("rows").is_some() => Self::Place,
            "prefab" => Self::Copy,
            "place" => Self::Place,
            _ => Self::Other,
        }
    }
    pub fn is_object(self) -> bool {
        matches!(self, Self::Object | Self::Light | Self::Copy)
    }
}

#[derive(Clone, Debug)]
pub struct Thing {
    pub kind: Kind,
    pub word: String,
    pub old: String,
    pub group: String,
    pub new: String,
    pub prefab: Option<String>,
    pub looks: Option<String>,
    pub shines: bool,
    pub file: usize,
    pub line: usize,
}
impl Thing {
    pub fn renamed(&self) -> bool {
        self.kind.is_object() && self.new != self.old
    }
}

#[derive(Clone, Default, Debug)]
pub struct Space {
    pub things: Vec<Thing>,
    pub folders: Vec<(String, usize, usize)>,
    pub told: Vec<(usize, usize, String)>,
}
impl Space {
    pub fn read(files: &[&Page]) -> Self {
        let mut space = Self::default();
        for (file, page) in files.iter().enumerate() {
            let tables = scan(&page.text);
            for b in blocks(&tables).iter().filter(|b| THINGS.contains(&b.word())) {
                let word = |key: &str| b.entry(key).and_then(|e| plain(&page.text[e.value.clone()]));
                let old = word("name").unwrap_or_default();
                space.things.push(Thing {
                    kind: Kind::of(b),
                    word: b.word().into(),
                    group: word("group").map(|g| tidy(&g)).unwrap_or_default(),
                    new: old.clone(),
                    old,
                    prefab: word("prefab"),
                    looks: word("prefab").or(word("model")).or(word("character")),
                    shines: b.all().any(|(t, e)| t.way(e).first().is_some_and(|k| k == "light")),
                    file,
                    line: b.root.line.start,
                });
            }
        }
        space.rename();
        space
    }
    pub fn find(&self, old: &str) -> Option<&Thing> {
        let rank = |t: &&Thing| THINGS.iter().position(|w| *w == t.word);
        self.things.iter().filter(|t| !old.is_empty() && t.old == old).min_by_key(rank)
    }
    pub fn at(&self, file: usize, line: usize) -> Option<&Thing> {
        self.things.iter().find(|t| t.file == file && t.line == line)
    }
    fn rename(&mut self) {
        let mut folders = BTreeMap::new();
        let own = |t: &Thing| if t.group.is_empty() { t.old.clone() } else { format!("{}/{}", t.group, t.old) };
        let objects = || self.things.iter().filter(|t| t.kind.is_object());
        let taken: Vec<String> = objects().filter(|t| !t.old.is_empty()).map(own).collect();
        for t in objects().filter(|t| !t.group.is_empty()) {
            let (mut old, mut new) = (String::new(), String::new());
            for part in t.group.split('/') {
                old = join(&old, part);
                new = join(&new, part);
                while taken.contains(&new) {
                    new += "_group";
                }
                folders.entry(old.clone()).or_insert((new.clone(), t.file, t.line));
                new = folders[&old].0.clone();
            }
        }
        let mut used: Vec<String> = folders.values().map(|f| f.0.clone()).collect();
        let mut order: Vec<&mut Thing> = self.things.iter_mut().filter(|t| t.kind.is_object()).collect();
        order.sort_by_key(|t| t.kind == Kind::Light);
        for t in order.into_iter().filter(|t| !t.old.is_empty() || !t.group.is_empty()) {
            let word = if t.old.is_empty() { t.looks.as_deref().unwrap_or(&t.word) } else { &t.old };
            let name = word.replace('/', "_");
            let above = folders.get(&t.group).map_or("", |f| f.0.as_str());
            let wish = join(above, &name);
            let more = (2..).map(|n| format!("{wish}_{n}"));
            t.new = std::iter::once(wish.clone()).chain(more).find(|n| !used.contains(n)).unwrap_or_default();
            used.push(t.new.clone());
            if !t.old.is_empty() && t.new != join(above, &t.old) {
                let why = format!("'{}' is called '{}' now, look for its old name in the scripts", t.old, t.new);
                self.told.push((t.file, t.line, why));
            }
        }
        self.folders = folders.into_values().collect();
        self.folders.sort();
    }
}
pub fn join(above: &str, name: &str) -> String {
    if above.is_empty() { name.into() } else { format!("{above}/{name}") }
}
fn tidy(group: &str) -> String {
    group.split('/').map(str::trim).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("/")
}

#[derive(Default, Debug)]
pub struct Index {
    pub scenes: BTreeMap<String, Space>,
    pub prefabs: BTreeMap<String, Space>,
}
impl Index {
    pub fn knows(&self, old: &str) -> bool {
        self.scenes.values().chain(self.prefabs.values()).any(|space| self.path(space, old).is_some())
    }
    pub fn mixed_up(&self, scene: &str, old: &str) -> Option<String> {
        let space = self.scenes.get(scene)?;
        let own = &space.find(old).filter(|t| t.renamed() && t.new.ends_with(&format!("/{old}")))?.new;
        let deep = |path: &str| path.matches('/').count();
        let same = |path: &String| path == old || path.ends_with(&format!("/{old}"));
        let mut all = self.paths(space, 0);
        all.extend(space.folders.iter().map(|f| f.0.clone()));
        all.iter().any(|p| p != own && same(p) && deep(p) <= deep(own)).then(|| own.clone())
    }
    fn paths(&self, space: &Space, level: usize) -> Vec<String> {
        let mut all = vec![];
        for t in space.things.iter().filter(|t| t.kind != Kind::Other) {
            let own = if t.kind == Kind::Place && !t.old.is_empty() { format!("{}1", t.old) } else { t.new.clone() };
            let inside = t.prefab.as_ref().and_then(|p| self.prefabs.get(p)).filter(|_| level < 8);
            all.extend(inside.into_iter().flat_map(|s| self.paths(s, level + 1)).map(|p| join(&own, &p)));
            all.push(own);
        }
        all
    }
    pub fn path(&self, space: &Space, old: &str) -> Option<String> {
        if let Some(t) = space.find(old) {
            return Some(if t.kind.is_object() { t.new.clone() } else { t.old.clone() });
        }
        let (first, rest) = old.split_once('/')?;
        let row = |t: &&Thing| {
            let number = first.strip_prefix(t.old.as_str()).unwrap_or_default();
            t.kind == Kind::Place && !t.old.is_empty() && number.parse::<u32>().is_ok()
        };
        if let Some(t) = space.find(first).filter(|t| t.kind == Kind::Object) {
            return Some(join(&t.new, rest));
        }
        let copy = space.find(first).filter(|t| t.kind == Kind::Copy);
        let above = copy.map(|t| t.new.clone()).unwrap_or_else(|| first.into());
        let inside = copy.or_else(|| space.things.iter().find(row))?.prefab.as_ref()?;
        Some(join(&above, &self.path(self.prefabs.get(inside)?, rest)?))
    }
}
