use super::{
    Project,
    attempt::Mark,
    file::same,
    objects::{Outline, Stage, join},
    query::text,
};
use crate::{
    ThingId, Value,
    actions::Change,
    schema::equal,
    text::{Block, Path, key},
};
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

struct Stood<'a> {
    file: &'a str,
    line: usize,
    block: &'a Arc<Block>,
}
impl Stood<'_> {
    fn head(&self) -> u32 {
        (self.line + if self.block.key.is_empty() { 0 } else { self.block.above() } + 1) as u32
    }
    fn is_blank(&self) -> bool {
        self.block.key.is_empty() && self.block.to_text().trim().is_empty()
    }
}
type All<'a> = BTreeMap<ThingId, Stood<'a>>;
type Leaves = BTreeMap<(String, String), Value>;

impl Project {
    pub(super) fn difference(&self, mark: &Mark) -> Vec<Change> {
        let none = Vec::new();
        let names: BTreeSet<&String> = self.files.keys().chain(mark.files.keys()).collect();
        let (mut old, mut new, mut shifted, mut spaced) = (All::new(), All::new(), BTreeSet::new(), vec![]);
        for name in names {
            let now = self.files.get(name);
            let disk = || Some(&now?.disk.as_ref()?.blocks);
            let was = mark.files.get(name).map(|f| &f.blocks).or_else(disk).unwrap_or(&none);
            let now = now.map_or(&none, |f| &f.blocks);
            if !same(was, now) {
                stand(name, was, &mut old);
                stand(name, now, &mut new);
                shifted.extend(moved(was, now));
                if super::file::text(was) != super::file::text(now) {
                    spaced.push(name);
                }
            }
        }
        let mut names = Names { p: self, known: BTreeMap::new() };
        let mut out = vec![];
        for (id, is) in &new {
            let object = names.of(is);
            let Some(was) = old.get(id) else {
                if !is.is_blank() {
                    out.push(one(object, "", Value::Null, content(is.block), is.file, is.head()));
                }
                continue;
            };
            let before = out.len();
            if was.file != is.file {
                out.push(one(object.clone(), "file", json!(was.file), json!(is.file), is.file, is.head()));
            } else if shifted.contains(id) {
                out.push(one(object.clone(), "order", json!(was.head()), json!(is.head()), is.file, is.head()));
            }
            if Arc::ptr_eq(was.block, is.block) {
                continue;
            }
            for ((part, key), old, new) in unlike(leaves(was.block), leaves(is.block)) {
                let way = Path::parse(&key).map(|p| p.parts().to_vec()).unwrap_or_default();
                let way = if part.is_empty() { way } else { [vec!["set".into(), part.clone()], way].concat() };
                let line = (is.line + is.block.line_of(&way) + 1) as u32;
                out.push(one(join(&object, &part), &key, old, new, is.file, line));
            }
            let (a, b) = (was.block.to_text(), is.block.to_text());
            if out.len() == before && a.trim() != b.trim() {
                out.push(one(object, "text", json!(a), json!(b), is.file, is.head()));
            }
        }
        for (_, was) in old.iter().filter(|(id, was)| !new.contains_key(*id) && !was.is_blank()) {
            let object = names.of(was);
            out.push(one(object, "", content(was.block), Value::Null, was.file, was.head()));
        }
        for file in spaced {
            if !out.iter().any(|c| c.file == *file) {
                out.push(one(String::new(), "text", Value::Null, Value::Null, file, 1));
            }
        }
        out.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
        out
    }
}
fn one(object: String, key: &str, old: Value, new: Value, file: &str, line: u32) -> Change {
    Change { object, key: key.into(), old, new, file: file.into(), line }
}
fn content(block: &Block) -> Value {
    if block.is_plain() { block.to_text().into() } else { block.values().clone() }
}
fn stand<'a>(file: &'a str, blocks: &'a [Arc<Block>], out: &mut All<'a>) {
    let mut line = 0;
    for block in blocks {
        if block.is_thing() {
            out.insert(block.id, Stood { file, line, block });
        }
        line += block.lines();
    }
}
struct Names<'p> {
    p: &'p Project,
    known: BTreeMap<Stage, Outline>,
}
impl Names<'_> {
    fn of(&mut self, at: &Stood) -> String {
        let name = text(at.block, "name");
        match Stage::of(at.file).filter(|_| at.block.is_object()) {
            _ if !name.is_empty() => name.into(),
            None if at.block.key.is_empty() => String::new(),
            None => format!("[{}]", at.block.key),
            Some(_) if !at.block.list => "/".into(),
            Some(stage) => {
                let outline = self.known.entry(stage).or_insert_with_key(|s| self.p.outline(s));
                let path = outline.of(at.block.id).map(|e| e.path.clone());
                path.unwrap_or_else(|| format!("{}:{}", at.file, at.head()))
            }
        }
    }
}
fn leaves(block: &Block) -> Leaves {
    let mut out = Leaves::new();
    for (word, value) in block.values().as_object().into_iter().flatten() {
        match value.as_object().filter(|_| word == "set" && block.may_copy()) {
            Some(parts) => parts.iter().for_each(|(part, table)| collect(part, "", table, &mut out)),
            None => collect("", &key(word), value, &mut out),
        }
    }
    out
}
fn collect(part: &str, way: &str, value: &Value, out: &mut Leaves) {
    match value.as_object().filter(|o| !o.is_empty()) {
        Some(all) => {
            for (word, value) in all {
                let word = key(word);
                let way = if way.is_empty() { word } else { format!("{way}.{word}") };
                collect(part, &way, value, out);
            }
        }
        None if way.is_empty() => {}
        None => drop(out.insert((part.into(), way.into()), value.clone())),
    }
}
fn unlike(mut old: Leaves, new: Leaves) -> Vec<((String, String), Value, Value)> {
    let mut out = vec![];
    for (at, value) in new {
        let was = old.remove(&at).unwrap_or_default();
        if !equal(&was, &value) {
            out.push((at, was, value));
        }
    }
    out.extend(old.into_iter().map(|(at, was)| (at, was, Value::Null)));
    out
}
fn moved(was: &[Arc<Block>], now: &[Arc<Block>]) -> Vec<ThingId> {
    let place: BTreeMap<ThingId, usize> = was.iter().enumerate().map(|(i, b)| (b.id, i)).collect();
    let both: Vec<(ThingId, usize)> =
        now.iter().filter(|b| b.is_thing()).filter_map(|b| Some((b.id, *place.get(&b.id)?))).collect();
    if both.is_sorted_by_key(|b| b.1) {
        return vec![];
    }
    let mut ends: Vec<usize> = vec![];
    let mut before: Vec<Option<usize>> = vec![None; both.len()];
    for (i, (_, at)) in both.iter().enumerate() {
        let len = ends.partition_point(|e| both[*e].1 < *at);
        before[i] = len.checked_sub(1).map(|l| ends[l]);
        if len == ends.len() { ends.push(i) } else { ends[len] = i }
    }
    let stays: BTreeSet<usize> = std::iter::successors(ends.last().copied(), |i| before[*i]).collect();
    both.iter().enumerate().filter(|(i, _)| !stays.contains(i)).map(|(_, b)| b.0).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_really_moved_counts() {
        let all: Vec<Arc<Block>> = (1..6).map(|n| Arc::new(Block::new(ThingId(n), "object", true, ""))).collect();
        let order = |ids: [usize; 5]| ids.iter().map(|i| all[i - 1].clone()).collect::<Vec<_>>();
        assert!(moved(&all, &all).is_empty());
        assert_eq!(moved(&all, &order([1, 4, 2, 3, 5])), [ThingId(4)]);
        assert_eq!(moved(&all, &order([2, 3, 4, 5, 1])), [ThingId(1)]);
    }
}
