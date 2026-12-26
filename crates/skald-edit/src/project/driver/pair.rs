use super::super::{file::Blocks, query::text};
use crate::{ThingId, text::Block};
use std::{collections::HashMap, sync::Arc};

type Key = fn(&Block) -> Option<String>;

pub fn pair(base: &Blocks, side: &mut Blocks) {
    let mut free: Vec<bool> = base.iter().map(|b| b.is_thing()).collect();
    let mut of: Vec<Option<usize>> = vec![None; side.len()];
    for key in [by_text as Key, by_name as Key] {
        let mut open: HashMap<String, Vec<usize>> = HashMap::new();
        for (k, b) in base.iter().enumerate().rev().filter(|(k, _)| free[*k]) {
            key(b).into_iter().for_each(|key| open.entry(key).or_default().push(k));
        }
        for (i, b) in side.iter().enumerate().filter(|(_, b)| b.is_thing()) {
            if of[i].is_none() {
                of[i] = key(b).and_then(|key| open.get_mut(&key)?.pop());
                of[i].iter().for_each(|k| free[*k] = false);
            }
        }
    }
    let mut last = 0;
    for (i, b) in side.iter().enumerate().filter(|(_, b)| b.is_thing()) {
        if of[i].is_none() {
            let fits = |k: &usize| free[*k] && alike(&base[*k], b);
            of[i] = (last..base.len()).find(fits).or_else(|| (0..last).find(fits));
            of[i].iter().for_each(|k| free[*k] = false);
        }
        last = of[i].map_or(last, |k| k + 1);
    }
    for (b, old) in side.iter_mut().zip(of) {
        let Some(old) = old.map(|k| &base[k]) else { continue };
        let mut new = b.with_id(old.id);
        new.adopt_rows(old);
        *b = if old.same(b) { old.clone() } else { Arc::new(new) };
    }
}
pub fn by_text(b: &Block) -> Option<String> {
    Some(b.to_text().trim_matches('\n').to_string())
}
pub fn by_name(b: &Block) -> Option<String> {
    let name = text(b, "name");
    if b.list { Some(format!("{}:{name}", b.key)).filter(|_| !name.is_empty()) } else { Some(format!("[{}]", b.key)) }
}
fn alike(a: &Block, b: &Block) -> bool {
    let (Some(x), Some(y)) = (a.values().as_object(), b.values().as_object()) else { return false };
    let count = |o: &serde_json::Map<String, crate::Value>| o.keys().filter(|k| *k != "name").count();
    let equal = x.iter().filter(|(k, v)| *k != "name" && y.get(*k) == Some(*v)).count();
    a.key == b.key && a.list == b.list && equal * 2 > count(x).max(count(y))
}
pub fn renames(base: &Blocks, side: &Blocks) -> Vec<(String, String)> {
    let is: HashMap<ThingId, &str> = names(side).collect();
    let moved = names(base).filter_map(|(id, old)| Some((old, *is.get(&id)?)).filter(|(old, new)| old != new));
    moved.map(|(old, new)| (old.to_string(), new.to_string())).collect()
}
pub fn names(blocks: &Blocks) -> impl Iterator<Item = (ThingId, &str)> {
    let named = blocks.iter().filter(|b| b.is_thing() && b.list && b.key == "object");
    named.map(|b| (b.id, text(b, "name"))).filter(|(_, name)| !name.is_empty())
}
