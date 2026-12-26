use super::{Blocks, Texts};
use crate::{
    ThingId, Value,
    project::{file::same, merge::alike, query::label},
    schema::equal,
    text::{Block, Path, key},
};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, LazyLock},
};

static NOTHING: LazyLock<Value> = LazyLock::new(|| Value::Object(Default::default()));

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PlayWhat {
    Key(String),
    Rows,
    Text,
    Added,
    Removed,
    Moved(String),
    Order,
    NewFile,
    NoFile,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlayChange {
    pub file: String,
    pub thing: ThingId,
    pub name: String,
    pub what: PlayWhat,
    pub old: Value,
    pub new: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meanwhile: Option<Value>,
}
impl PlayChange {
    fn new(file: &str, b: &Block, what: PlayWhat) -> Self {
        let name = label(file, b);
        let (file, thing) = (file.to_string(), b.id);
        Self { file, thing, name, what, old: Value::Null, new: Value::Null, meanwhile: None }
    }
    fn unless(mut self, clash: bool) -> Self {
        self.meanwhile = clash.then_some(Value::Null);
        self
    }
    pub(super) fn files(&self) -> impl Iterator<Item = &str> {
        let to = if let PlayWhat::Moved(to) = &self.what { Some(to.as_str()) } else { None };
        std::iter::once(self.file.as_str()).chain(to)
    }
}

#[derive(Clone, Copy)]
pub(super) struct At<'a> {
    pub file: &'a str,
    pub block: &'a Arc<Block>,
}
pub(super) type Things<'a> = BTreeMap<ThingId, At<'a>>;

pub(super) fn things<'a>(texts: &'a Texts, only: &BTreeSet<&str>) -> Things<'a> {
    let mut all = Things::new();
    for (file, blocks) in texts.iter().filter(|(f, _)| only.contains(f.as_str())) {
        let own = blocks.iter().filter(|b| b.is_thing());
        all.extend(own.map(|block| (block.id, At { file, block })));
    }
    all
}
pub(super) fn touched<'a>(all: [&'a Texts; 3]) -> BTreeSet<&'a str> {
    let alike = |a: Option<&Blocks>, b: Option<&Blocks>| match (a, b) {
        (Some(a), Some(b)) => same(a, b),
        (a, b) => a.is_none() && b.is_none(),
    };
    let names = all.into_iter().flat_map(|t| t.keys());
    let differs = |f: &&String| !alike(all[0].get(*f), all[1].get(*f)) || !alike(all[1].get(*f), all[2].get(*f));
    names.filter(differs).map(String::as_str).collect()
}
pub(super) fn is_same(a: Option<&Blocks>, b: Option<&Blocks>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| Arc::ptr_eq(a, b) || a.same(b)),
        (a, b) => a.is_none() && b.is_none(),
    }
}

struct Compare<'a> {
    start: Things<'a>,
    base: Things<'a>,
    now: Things<'a>,
    out: Vec<PlayChange>,
}
pub(super) fn changes(start: &Texts, base: &Texts, now: &Texts) -> Vec<PlayChange> {
    let files = touched([start, base, now]);
    let of = |t| things(t, &files);
    let mut c = Compare { start: of(start), base: of(base), now: of(now), out: vec![] };
    for file in &files {
        let [was, old, new] = [start, base, now].map(|t| t.get(*file));
        match (old, new) {
            (Some(old), Some(new)) if old[0].id != new[0].id => {
                let line = PlayChange::new(file, &new[0], PlayWhat::NewFile);
                c.out.push(line.unless(!is_same(was, Some(old))));
            }
            (Some(old), Some(new)) => {
                c.present(file, new);
                c.missing(file, old);
                c.order(file, was, old, new);
            }
            (None, Some(new)) if !is_same(was, Some(new)) => {
                let line = PlayChange::new(file, &new[0], PlayWhat::NewFile);
                c.out.push(line.unless(was.is_some()));
                c.moved_in(file, new);
            }
            (Some(old), None) if was.is_some() => {
                let line = PlayChange::new(file, &old[0], PlayWhat::NoFile);
                c.out.push(line.unless(!is_same(was, Some(old))));
            }
            _ => {}
        }
    }
    c.out
}
impl<'a> Compare<'a> {
    fn present(&mut self, file: &str, new: &'a Blocks) {
        for b in new.iter().filter(|b| b.is_thing()) {
            let was = self.start.get(&b.id).copied();
            match self.base.get(&b.id).copied() {
                Some(old) => self.thing(file, was, old, b),
                None if was.is_some_and(|w| alike(w.block, b)) => {}
                None => {
                    let taken = !b.list && self.base.values().any(|x| x.file == file && x.block.key == b.key);
                    self.out.push(PlayChange::new(file, b, PlayWhat::Added).unless(was.is_some() || taken));
                }
            }
        }
    }
    fn moved_in(&mut self, file: &str, new: &'a Blocks) {
        for b in new.iter().skip(1).filter(|b| b.is_thing()) {
            if let Some(old) = self.base.get(&b.id).copied() {
                self.thing(file, self.start.get(&b.id).copied(), old, b);
            }
        }
    }
    fn missing(&mut self, file: &str, old: &'a Blocks) {
        for b in old.iter().filter(|b| b.is_thing() && !self.now.contains_key(&b.id)) {
            let clash = self.start.get(&b.id).is_none_or(|w| !alike(w.block, b));
            self.out.push(PlayChange::new(file, b, PlayWhat::Removed).unless(clash));
        }
    }
    fn order(&mut self, file: &str, was: Option<&Blocks>, old: &Blocks, new: &Blocks) {
        let ids = |b: &Blocks| -> Vec<ThingId> { b.iter().filter(|b| b.is_thing()).map(|b| b.id).collect() };
        let (a, b) = (ids(old), ids(new));
        let row = |a: &[ThingId], other: &[ThingId]| -> Vec<ThingId> {
            let there: BTreeSet<&ThingId> = other.iter().collect();
            a.iter().filter(|i| there.contains(i)).copied().collect()
        };
        let own = was.is_none_or(|w| row(&ids(w), &b) != row(&b, &ids(w)));
        if own && row(&a, &b) != row(&b, &a) {
            self.out.push(PlayChange::new(file, &old[0], PlayWhat::Order));
        }
    }
    fn thing(&mut self, file: &str, was: Option<At>, old: At, new: &Arc<Block>) {
        if old.file != file && was.is_none_or(|w| w.file != file) {
            let clash = was.is_some_and(|w| w.file != old.file);
            self.out.push(PlayChange::new(old.file, new, PlayWhat::Moved(file.into())).unless(clash));
        }
        if Arc::ptr_eq(old.block, new) || old.block.same(new) || was.is_some_and(|w| w.block.same(new)) {
            return;
        }
        let was = was.map_or(old.block, |w| w.block);
        let line = |what| PlayChange::new(file, new, what);
        let count = self.out.len();
        if shape(old.block) == shape(new) && !new.is_plain() {
            let mut keys = vec![];
            walk("", [Some(was.values()), Some(old.block.values()), Some(new.values())], &mut keys);
            for (path, [a, b, c]) in keys {
                let clash = !fits(a, b);
                let mut l = line(PlayWhat::Key(path));
                (l.old, l.new) = (a.cloned().unwrap_or_default(), c.cloned().unwrap_or_default());
                l.meanwhile = clash.then(|| b.cloned().unwrap_or_default());
                self.out.push(l);
            }
            let [a, b, c] = [was, old.block, new].map(|b| rows(b));
            if b != c && a != c {
                let mut l = line(PlayWhat::Rows).unless(a != b);
                (l.old, l.new) = (count_rows(was), count_rows(new));
                self.out.push(l);
            }
        }
        if self.out.len() == count && !alike(old.block, new) && !alike(was, new) {
            self.out.push(line(PlayWhat::Text).unless(!alike(was, old.block)));
        }
    }
}
fn shape(b: &Block) -> (&str, bool, bool) {
    (&b.key, b.list, b.rows().is_some())
}
fn rows(b: &Block) -> String {
    let mut text = String::new();
    b.rows().into_iter().for_each(|r| r.push_text(&mut text));
    text
}
fn count_rows(b: &Block) -> Value {
    b.rows().map_or(0, |r| r.rows().count()).into()
}
fn fits(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => equal(a, b),
        (a, b) => a.is_none() && b.is_none(),
    }
}
fn walk<'v>(path: &str, [was, old, new]: [Option<&'v Value>; 3], out: &mut Vec<(String, [Option<&'v Value>; 3])>) {
    if fits(old, new) || fits(was, new) {
        return;
    }
    let is_part = path == "set" || path.starts_with("set.");
    let from_nothing = is_part && new.and_then(|n| n.as_object()).is_some_and(|n| !n.is_empty());
    let (Some(Value::Object(a)), Some(Value::Object(b))) = (old.or(from_nothing.then_some(&*NOTHING)), new) else {
        if Path::parse(path).is_ok() {
            out.push((path.into(), [was, old, new]));
        }
        return;
    };
    let keys: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
    for k in keys {
        let to = if path.is_empty() { key(k) } else { format!("{path}.{}", key(k)) };
        walk(&to, [was.and_then(|w| w.get(k)), a.get(k), b.get(k)], out);
    }
}
