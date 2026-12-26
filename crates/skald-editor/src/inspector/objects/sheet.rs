use super::{
    forms::{self, Line},
    order,
};
use crate::{docs::Docs, edits::objects, inspector::names};
use skald_core::scene::object::{Owner, look, own};
use skald_edit::{Item, ObjectValues, Objects, Project, Value, json};
use std::sync::Arc;

pub const PLACE: [&str; 5] = ["pos", "rot", "scale", "ground", "at"];

pub struct Part {
    pub word: String,
    pub title: String,
    pub help: String,
    pub file: String,
    pub icon: &'static str,
    pub known: bool,
    pub lines: Vec<Line>,
}
pub struct Sheet {
    stamp: u64,
    pub items: Vec<Item>,
    pub all: Arc<Objects>,
    pub at: Vec<usize>,
    pub full: Vec<ObjectValues>,
    pub inner: Vec<Option<ObjectValues>>,
    pub written: Vec<ObjectValues>,
    pub place: Vec<Line>,
    pub look: Vec<Line>,
    pub rest: Vec<Line>,
    pub parts: Vec<Part>,
    pub some: Vec<String>,
    pub changes: Vec<Value>,
}

impl Sheet {
    pub fn read(docs: &mut Docs, items: &[Item], old: Option<Arc<Self>>) -> Option<Arc<Self>> {
        let stamp = docs.stamp();
        let old = old.filter(|o| o.items == items);
        if let Some(old) = old.as_ref().filter(|o| o.stamp == stamp && !docs.p.is_open()) {
            return Some(old.clone());
        }
        let found: Vec<(Item, Arc<Objects>, usize)> =
            items.iter().filter_map(|i| docs.p.object_at(*i).map(|(all, at)| (*i, all, at))).collect();
        let all = found.last()?.1.clone();
        let changes = match old {
            Some(old) if docs.p.is_open() => old.changes.clone(),
            _ => changes(&mut docs.p, items),
        };
        let p = &docs.p;
        let full: Vec<ObjectValues> = found.iter().map(|(_, all, i)| p.object_values(all, *i)).collect();
        let is_place = |l: &Line| PLACE.contains(&l.path.as_str());
        let (place, rest): (Vec<Line>, Vec<Line>) = forms::lines("", &own().fields).into_iter().partition(is_place);
        let (parts, some) = parts(p, &full);
        Some(Arc::new(Self {
            stamp,
            items: items.to_vec(),
            all,
            at: found.iter().map(|f| f.2).collect(),
            inner: found.iter().map(|(_, all, i)| p.prefab_values(all, *i)).collect(),
            written: found.iter().map(|(_, all, i)| p.written_values(all, *i)).collect(),
            full,
            place,
            look: forms::lines("", &look().fields),
            rest: rest.into_iter().filter(|l| l.path != "active").collect(),
            parts,
            some,
            changes,
        }))
    }
    pub fn values(&self, p: &Project, way: &str) -> Vec<Value> {
        let usual = p.default_of(way).unwrap_or_default();
        self.full.iter().map(|v| v.get(way).unwrap_or_else(|| usual.clone())).collect()
    }
    pub fn is_written(&self, way: &str) -> bool {
        self.written.iter().any(|w| w.get(way).is_some())
    }
    pub fn is_copy(&self) -> bool {
        self.inner.iter().any(Option::is_some)
    }
    pub fn below(&self, p: &Project, way: &str) -> Option<Value> {
        let inner = self.inner.first()?.as_ref()?;
        inner.get(way).or_else(|| p.default_of(way))
    }
    pub fn has_same_parts(&self, other: &Self) -> bool {
        self.parts.iter().map(|p| &p.word).eq(other.parts.iter().map(|p| &p.word))
    }
    pub fn takes(&self, way: &str) -> bool {
        let own = self.place.iter().chain(&self.look).chain(&self.rest);
        own.chain(self.parts.iter().flat_map(|p| &p.lines)).any(|l| l.path == way)
    }
}
fn changes(p: &mut Project, items: &[Item]) -> Vec<Value> {
    let [one] = items else { return vec![] };
    let made = p.object_at(*one).is_some_and(|(all, i)| all.instance(i).is_some());
    let answer = made.then(|| objects::run(p, "prefab.changes", items, json!({})).ok()).flatten();
    answer.and_then(|a| a.more.get("changes")?.as_array().cloned()).unwrap_or_default()
}
fn parts(p: &Project, full: &[ObjectValues]) -> (Vec<Part>, Vec<String>) {
    let Some(first) = full.first() else { return (vec![], vec![]) };
    let mut common: Vec<&String> = first.components().keys().filter(|w| full.iter().all(|v| v.has(w))).collect();
    common.sort_by(|a, b| (order::rank(a), a).cmp(&(order::rank(b), b)));
    let mut some: Vec<String> = full.iter().flat_map(|v| v.components().keys()).cloned().collect();
    some.sort();
    some.dedup();
    some.retain(|w| !common.contains(&w));
    (common.into_iter().map(|w| part(p, w)).collect(), some)
}
fn part(p: &Project, word: &str) -> Part {
    let known = p.components.find(word).ok();
    let bare = word.rsplit(':').next().unwrap_or(word);
    Part {
        word: word.into(),
        title: names::plain(bare),
        help: known.map(|c| c.help.clone()).unwrap_or_default(),
        file: known.filter(|c| c.from != Owner::Engine).map(|c| c.file.clone()).unwrap_or_default(),
        icon: order::icon(word),
        known: known.is_some(),
        lines: known.map(|c| forms::lines(word, &c.fields)).unwrap_or_default(),
    }
}
