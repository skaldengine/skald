use super::{live::Made, search};
use crate::{editor::Cx, tree::filter::Filter};
use skald_edit::{Info, Item, Kind, Objects, ThingId, ThingKind};
use std::{
    collections::{BTreeSet, HashMap},
    sync::Arc,
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum What {
    Around(usize),
    Row(Item, u32),
    Object(usize),
    Live(u32),
    Made(usize),
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Line {
    pub what: What,
    pub depth: u16,
    pub open: Option<bool>,
}
type Key = (u64, String, usize, u64, Vec<Made>);

#[derive(Default)]
pub struct Lines {
    pub list: Vec<Line>,
    pub all: Option<Arc<Objects>>,
    pub around: Arc<Vec<Info>>,
    pub turned: BTreeSet<String>,
    pub turns: usize,
    key: Option<Key>,
}

impl Lines {
    pub fn refresh(&mut self, cx: &mut Cx, all: &Arc<Objects>, text: &str) {
        let filter = Filter::read(text);
        let s = &cx.ed.select;
        let state = match filter.of_state() {
            true => {
                s.revision() * 1_000_003 + (s.hidden.len() * 1009 + s.locked.len() * 31) as u64 + cx.ed.review.turn()
            }
            false => 0,
        };
        let live = super::live::list(cx);
        let same = self.all.as_ref().is_some_and(|old| Arc::ptr_eq(old, all));
        let key = (cx.ed.docs.stamp(), text.to_string(), self.turns, state, live);
        let still = self.key.as_ref().is_some_and(|k| {
            (&k.1, k.2, k.3, &k.4) == (&key.1, key.2, key.3, &key.4) && (k.0 == key.0 || cx.ed.docs.p.is_open())
        });
        if same && still {
            return;
        }
        self.around = cx.ed.docs.list();
        self.all = Some(all.clone());
        self.list.clear();
        let searches = !text.trim().is_empty();
        self.beside(cx, &filter, searches, true);
        let shown = searches.then(|| search::hits(cx.ed, all, &filter));
        self.walk(all, shown.as_deref());
        self.beside(cx, &filter, searches, false);
        self.made(&key.4);
        self.key = Some(key);
    }
    fn made(&mut self, all: &[Made]) {
        if all.is_empty() {
            self.turned.retain(|key| !key.starts_with("live "));
            return;
        }
        let shown = self.turned.contains("live");
        self.list.push(Line { what: What::Made(all.len()), depth: 0, open: Some(shown) });
        let mut below: HashMap<Option<u32>, Vec<u32>> = HashMap::new();
        for (id, up) in all.iter().rev().filter(|_| shown) {
            below.entry(*up).or_default().push(*id);
        }
        let mut open: Vec<(u32, u16)> = below.remove(&None).unwrap_or_default().into_iter().map(|id| (id, 1)).collect();
        while let Some((id, depth)) = open.pop() {
            let more = below.remove(&Some(id));
            let is_open = more.is_some().then(|| self.turned.contains(&live_key(id)));
            self.list.push(Line { what: What::Live(id), depth, open: is_open });
            if is_open == Some(true) {
                open.extend(more.into_iter().flatten().map(|id| (id, depth + 1)));
            }
        }
    }
    fn beside(&mut self, cx: &Cx, filter: &Filter, searches: bool, whole: bool) {
        let around = self.around.clone();
        for (n, info) in around.iter().enumerate() {
            let fits = match info.kind {
                Kind::Thing(ThingKind::Object) => false,
                Kind::Thing(_) => !whole,
                Kind::Root => whole && info.file.matches('/').count() < 2,
                Kind::Table => whole && info.key != "root",
            };
            if !fits || searches && !filter.fits(&crate::tree::seen(cx, info)) {
                continue;
            }
            let open = (info.rows > 0).then(|| self.turned.contains(&around_key(info.id)));
            self.list.push(Line { what: What::Around(n), depth: 0, open });
            if open == Some(true) {
                let rows = cx.ed.docs.p.rows(info.id).into_iter().zip(1..);
                let line = |(r, n)| Line { what: What::Row(Item::row(info.id, r), n), depth: 1, open: None };
                self.list.extend(rows.map(line));
            }
        }
    }
    fn walk(&mut self, all: &Objects, shown: Option<&[bool]>) {
        let mut open: Vec<(usize, u16)> = all.top().iter().rev().map(|i| (*i, 0)).collect();
        while let Some((i, depth)) = open.pop() {
            if shown.is_some_and(|s| !s[i]) {
                continue;
            }
            let below = all.below(i);
            let has = below.iter().any(|b| shown.is_none_or(|s| s[*b]));
            let is_open = has.then(|| shown.is_some() || self.is_open(all, i));
            self.list.push(Line { what: What::Object(i), depth, open: is_open });
            if is_open == Some(true) {
                open.extend(below.iter().rev().map(|b| (*b, depth + 1)));
            }
        }
    }
    fn is_open(&self, all: &Objects, i: usize) -> bool {
        self.turned.contains(&key_of(all, i)) != all.is_root(i)
    }
    pub fn fold(&mut self, line: &Line) {
        let Some(key) = self.fold_key(line) else { return };
        if !self.turned.remove(&key) {
            self.turned.insert(key);
        }
        self.turns += 1;
    }
    fn fold_key(&self, line: &Line) -> Option<String> {
        match line.what {
            What::Object(i) => self.all.as_ref().map(|all| key_of(all, i)),
            What::Around(n) => self.around.get(n).map(|i| around_key(i.id)),
            What::Made(_) => Some("live".into()),
            What::Live(id) => Some(live_key(id)),
            What::Row(..) => None,
        }
    }
    pub fn is_shut(&self) -> bool {
        let root = |i: usize| self.all.as_ref().is_some_and(|all| all.is_root(i));
        !self.list.iter().any(|l| matches!(l.what, What::Object(i) if l.open == Some(true) && !root(i)))
    }
    pub fn fold_all(&mut self, shut: bool) {
        self.turned.clear();
        if let Some(all) = self.all.clone().filter(|_| !shut) {
            let more = (0..all.len()).filter(|i| !all.below(*i).is_empty() && !all.is_root(*i));
            self.turned = more.map(|i| key_of(&all, i)).collect();
        }
        self.turns += 1;
    }
    pub fn open_to(&mut self, i: usize) -> bool {
        let Some(all) = self.all.clone() else { return false };
        let mut some = false;
        let mut next = all.parent(i);
        while let Some(up) = next {
            if !self.is_open(&all, up) {
                let key = key_of(&all, up);
                if !self.turned.remove(&key) {
                    self.turned.insert(key);
                }
                some = true;
            }
            next = all.parent(up);
        }
        self.turns += some as usize;
        some
    }
    pub fn item(&self, cx: &Cx, line: &Line) -> Option<Item> {
        match line.what {
            What::Object(i) => cx.ed.docs.p.object_item(self.all.as_ref()?, i),
            What::Around(n) => self.around.get(n).map(|i| i.id.into()),
            What::Row(item, _) => Some(item),
            What::Live(_) | What::Made(_) => None,
        }
    }
    pub fn position(&self, cx: &Cx, item: Item) -> Option<usize> {
        if let Some((_, i)) = cx.ed.docs.p.object_at(item) {
            return self.list.iter().position(|l| l.what == What::Object(i));
        }
        self.list.iter().position(|l| match l.what {
            What::Around(n) => item.row.is_none() && self.around.get(n).is_some_and(|i| i.id == item.thing),
            What::Row(row, _) => row == item,
            _ => false,
        })
    }
}
fn key_of(all: &Objects, i: usize) -> String {
    format!("{}/{}", all.file(), all.path(i).trim_start_matches('/'))
}
fn live_key(id: u32) -> String {
    format!("live {id}")
}
fn around_key(id: ThingId) -> String {
    format!("#{}", id.0)
}
