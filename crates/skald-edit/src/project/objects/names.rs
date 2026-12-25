use super::{
    Entry, Layer, Moved, Outline,
    outline::{is_below, join, parent},
    values::deep,
};
use crate::{
    ThingId, Value, json,
    project::Project,
    text::{Path, Style},
};
use anyhow::Result;
use skald_core::scene::object::Want;
use std::collections::BTreeSet;

const LINKS: [(&str, &[&str]); 6] = [
    ("joint", &["a", "b"]),
    ("rope", &["a", "b"]),
    ("cloth", &["pin.*.to"]),
    ("scatter", &["on.*"]),
    ("camera", &["focus_on"]),
    ("vehicle", &["body", "wheel.*.name"]),
];

#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Move {
    pub id: Option<ThingId>,
    pub from: String,
    pub to: String,
    pub alone: bool,
}
pub(super) fn mapped(path: &str, moves: &[Move]) -> String {
    let hit = moves.iter().find(|m| path == m.from || !m.alone && is_below(path, &m.from));
    hit.map_or_else(|| path.into(), |m| format!("{}{}", m.to, &path[m.from.len()..]))
}
pub(super) fn paths(outline: &Outline) -> BTreeSet<&str> {
    outline.all.iter().map(|e| e.path.as_str()).filter(|p| !p.is_empty()).collect()
}
pub(super) fn resolve(names: &BTreeSet<&str>, from: &str, word: &str) -> Option<String> {
    if let Some(path) = word.strip_prefix('/') {
        return names.contains(path).then(|| path.into());
    }
    let mut around = from;
    loop {
        let path = join(around, word);
        if names.contains(path.as_str()) {
            return Some(path);
        }
        if around.is_empty() {
            return None;
        }
        around = parent(around);
    }
}
pub(super) fn word_for(names: &BTreeSet<&str>, from: &str, to: &str, old: &str, whole: bool) -> String {
    if old.starts_with('/') {
        return format!("/{to}");
    }
    let mut starts: Vec<usize> = to.match_indices('/').map(|(i, _)| i + 1).rev().chain([0]).collect();
    if whole {
        starts.reverse();
    }
    let fits = |i: &usize| resolve(names, from, &to[*i..]).as_deref() == Some(to);
    starts.into_iter().find(fits).map_or_else(|| format!("/{to}"), |i| to[i..].into())
}

impl Project {
    pub(super) fn words_of(&self, entry: &Entry) -> Vec<(Vec<String>, String)> {
        let mut out = vec![];
        for (word, stated) in self.full(entry).components {
            let Ok(component) = self.components.find(&word) else { continue };
            for field in component.fields.iter().filter(|f| matches!(f.want, Want::Object | Want::Objects)) {
                let way = vec![word.clone(), field.name.clone()];
                match stated.get(&field.name).or(field.default.as_ref()) {
                    Some(Value::String(text)) => out.push((way, text.clone())),
                    Some(Value::Array(list)) => {
                        let texts = list.iter().enumerate().filter_map(|(i, v)| Some((i, v.as_str()?)));
                        out.extend(texts.map(|(i, t)| ([&way[..], &[i.to_string()]].concat(), t.to_string())));
                    }
                    _ => {}
                }
            }
        }
        out
    }
    pub(super) fn links_in(&self, outline: &Outline) -> Vec<(ThingId, Vec<String>, String)> {
        let files = self.stage_files(&outline.stage);
        let blocks = files.iter().filter_map(|f| self.files.get(f)).flat_map(|f| &f.blocks);
        let mut out = vec![];
        for block in blocks.filter(|b| b.is_thing() && !b.is_plain()) {
            for pattern in LINKS.iter().filter(|l| l.0 == block.key).flat_map(|l| l.1) {
                spread(block.values(), &pattern.split('.').collect::<Vec<_>>(), &mut vec![], &mut |way, text| {
                    out.push((block.id, way.to_vec(), text.to_string()));
                });
            }
        }
        out
    }
    pub(super) fn adapt(&mut self, before: &Outline, moves: &[Move], out: &mut Moved) -> Result<()> {
        let after = self.outline(&before.stage);
        let (old, new) = (paths(before), paths(&after));
        let next = |from: &str, word: &str| {
            let was = resolve(&old, from, word)?;
            let (from, to) = (mapped(from, moves), mapped(&was, moves));
            let still = resolve(&new, &from, word).is_some_and(|now| now == to) || !new.contains(to.as_str());
            (!still).then(|| word_for(&new, &from, &to, word, was == word))
        };
        for (id, way, word) in self.links_in(before) {
            let Some(name) = next("", &word) else { continue };
            let at = self.stands_at(id).map(|(file, line)| format!("{file}:{line}")).unwrap_or_default();
            out.references.push(json!({ "object": at, "key": way.join("."), "old": word, "new": name }));
            self.change(id, |b| b.write(&Path::from(&way[..]), Some(&json!(name)), Style::default()))?;
        }
        for entry in &before.all {
            for (way, word) in self.words_of(entry) {
                let Some(name) = next(&entry.path, &word) else { continue };
                self.point(entry, &mapped(&entry.path, moves), &way, &word, &name, out)?;
            }
        }
        Ok(())
    }
    pub(super) fn point(
        &mut self,
        entry: &Entry,
        shown: &str,
        way: &[String],
        word: &str,
        name: &str,
        out: &mut Moved,
    ) -> Result<()> {
        let at = |l: &Layer| self.layer(l).and_then(|t| deep(t.get(&way[0])?, &way[1..2])).is_some();
        let key = way.join(".");
        if !entry.layers.iter().take(1).any(at) && entry.layers.iter().skip(1).any(at) {
            let text = format!("{key} of '{shown}' names '{word}' in a prefab, give this copy its own: '{name}'");
            out.warnings.push(text);
            return Ok(());
        }
        out.references.push(json!({ "object": shown, "key": key, "old": word, "new": name }));
        self.put_value(entry, &entry.layers[0].clone(), way, json!(name))
    }
}
fn spread(value: &Value, pattern: &[&str], way: &mut Vec<String>, found: &mut dyn FnMut(&[String], &str)) {
    match (pattern.split_first(), value) {
        (None, Value::String(text)) => found(way, text),
        (Some((&"*", rest)), Value::Array(list)) => {
            for (i, value) in list.iter().enumerate() {
                way.push(i.to_string());
                spread(value, rest, way, found);
                way.pop();
            }
        }
        (Some((key, rest)), Value::Object(all)) => {
            if let Some(value) = all.get(*key) {
                way.push(key.to_string());
                spread(value, rest, way, found);
                way.pop();
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_is_looked_up_from_the_nearest() {
        let names = BTreeSet::from(["lever", "gate", "gate/lever", "gate/door", "hall", "hall/bell"]);
        let find = |from: &str, word: &str| resolve(&names, from, word).unwrap_or_default();
        assert_eq!(find("gate/door", "lever"), "gate/lever");
        assert_eq!(find("gate/door", "/lever"), "lever");
        assert_eq!((find("hall/bell", "lever"), find("hall", "gong")), ("lever".into(), String::new()));
        assert_eq!(word_for(&names, "gate/door", "gate/lever", "x", false), "lever");
        assert_eq!(word_for(&names, "gate/door", "lever", "x", false), "/lever");
        assert_eq!(word_for(&names, "gate", "hall/bell", "x", false), "hall/bell");
    }
}
