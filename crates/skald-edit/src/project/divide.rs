use super::{
    Project,
    file::File,
    fresh,
    gather::gathered,
    query::{kind, text},
};
use crate::{Kind, ThingId, ThingKind, text::Block};
use anyhow::{Result, ensure};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

pub const LONG: usize = 500;
const SMALL: usize = 12;
const REST: &str = "things";

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Split {
    pub file: String,
    pub lines: usize,
    pub rows: usize,
}
type Target = Option<String>;

impl Project {
    pub fn length(&self, file: &str) -> (usize, usize) {
        let b = self.files.get(file).map(|f| f.blocks.as_slice()).unwrap_or_default();
        let rows: usize = b.iter().filter_map(|b| b.rows()).map(|r| r.count()).sum();
        (b.iter().map(|b| b.lines()).sum::<usize>() - rows, rows)
    }
    pub fn split(&mut self, scene: &str, max: usize) -> Result<Vec<Split>> {
        self.edit(&format!("Split {scene}"), |p| {
            let main = format!("scenes/{scene}.toml");
            for file in p.scene_files(scene) {
                if p.length(&file).0 > max {
                    let dir = if file == main { format!("scenes/{scene}") } else { file.replace(".toml", "") };
                    p.divide(&file, &dir, file == main, max)?;
                }
            }
            let one = |f: String| {
                let (lines, rows) = p.length(&f);
                Split { file: f, lines, rows }
            };
            Ok(p.scene_files(scene).into_iter().map(one).collect())
        })
    }
    fn divide(&mut self, file: &str, dir: &str, main: bool, max: usize) -> Result<()> {
        let soil = self.soil(file);
        let blocks = self.files[file].blocks.clone();
        let sections = blocks.iter().any(|b| heading(b).is_some() && !head(b, main));
        let mut stay = vec![];
        let mut out: BTreeMap<String, Vec<Arc<Block>>> = BTreeMap::new();
        let mut part: Target = None;
        for b in &blocks {
            if let Some((short, full)) = heading(b).filter(|_| !head(b, main)) {
                part = Some(if out.contains_key(&short) { full } else { short });
                if !b.is_thing() {
                    out.entry(part.clone().unwrap()).or_default().push(b.clone());
                    continue;
                }
            }
            let to = if head(b, main) { None } else { target(b, &soil, &part, sections) };
            match to {
                Some(t) => out.entry(t).or_default().push(b.clone()),
                None => stay.push(b.clone()),
            }
        }
        small_ones(&mut out, &soil);
        self.touch(file);
        self.files.get_mut(file).unwrap().blocks = stay;
        for (name, all) in out {
            let all = gathered(all, &soil, &mut || fresh(&mut self.next))?;
            self.lay_out(dir, &name, all, max)?;
        }
        Ok(())
    }
    fn lay_out(&mut self, dir: &str, name: &str, all: Vec<Arc<Block>>, max: usize) -> Result<()> {
        let mut parts: Vec<Vec<Arc<Block>>> = vec![vec![]];
        let mut n = 0;
        for b in all {
            let gap = !b.to_text().ends_with("\n\n") as usize;
            let lines = b.lines() + gap - b.rows().map_or(0, |r| r.count());
            if n + lines > max && n > 0 {
                parts.push(vec![]);
                n = 0;
            }
            n += lines;
            parts.last_mut().unwrap().push(b);
        }
        let wide = parts.len().to_string().len();
        for (i, all) in parts.into_iter().enumerate() {
            let base = if i == 0 { format!("{dir}/{name}") } else { format!("{dir}/{name}_{:0wide$}", i + 1) };
            let more = (2..).map(|n| format!("{base}_{n}.toml"));
            let free = |f: &String| !self.files.contains_key(f) && !self.game.join(f).exists();
            let file = std::iter::once(format!("{base}.toml")).chain(more).find(free).unwrap();
            self.touch(&file);
            let root = fresh(&mut self.next);
            self.files.insert(file.clone(), File::empty(&file, root));
            self.put(&file, None, all)?;
        }
        Ok(())
    }
    fn soil(&self, file: &str) -> Vec<BTreeSet<String>> {
        let scene = file.trim_start_matches("scenes/").split(['/', '.']).next().unwrap_or_default();
        let mut all: Vec<BTreeSet<String>> = vec![];
        for id in self.scene(scene) {
            let on = self.block(id).filter(|b| b.key == "scatter").and_then(|b| b.values().get("on")?.as_array());
            let on: BTreeSet<String> = on.into_iter().flatten().filter_map(|n| Some(n.as_str()?.into())).collect();
            if on.is_empty() {
                continue;
            }
            let (mut with, rest): (Vec<_>, Vec<_>) = all.into_iter().partition(|a| !a.is_disjoint(&on));
            with.push(on);
            all = rest;
            all.push(with.into_iter().flatten().collect());
        }
        all
    }
}
pub(super) fn grown_on(b: &Block, soil: &[BTreeSet<String>]) -> Option<usize> {
    let tags = b.values().get("tags").and_then(|t| t.as_array()).into_iter().flatten().filter_map(|t| t.as_str());
    let names: Vec<&str> = tags.chain([text(b, "name"), text(b, "model")]).filter(|n| !n.is_empty()).collect();
    soil.iter().position(|s| names.iter().any(|n| s.contains(*n)))
}
fn head(b: &Block, main: bool) -> bool {
    b.key.is_empty() && b.is_thing() || (main && (kind(b) == Kind::Table || kind(b) == Kind::Thing(ThingKind::Zone)))
}
fn target(b: &Block, soil: &[BTreeSet<String>], part: &Target, sections: bool) -> Target {
    let group = text(b, "group");
    if !group.is_empty() {
        return Some(group.split('/').map(slug).collect::<Vec<_>>().join("/"));
    }
    if sections {
        return part.clone();
    }
    if !b.is_thing() || (b.key == "entity" && !text(b, "name").is_empty()) {
        return None;
    }
    if let Some(i) = grown_on(b, soil) {
        return soil[i].first().map(|n| slug(n));
    }
    let tag = b.values().get("tags").and_then(|t| t.get(0)).and_then(|t| t.as_str());
    let name = match (b.key.as_str(), tag) {
        (_, Some(t)) => slug(t),
        ("light", _) => "lights".into(),
        ("water" | "mist", _) => "water".into(),
        ("scatter", _) => "plants".into(),
        ("prefab", _) => "prefabs".into(),
        _ => REST.into(),
    };
    Some(name)
}
fn small_ones(out: &mut BTreeMap<String, Vec<Arc<Block>>>, soil: &[BTreeSet<String>]) {
    let few = |b: &Vec<Arc<Block>>| b.len() < 3 && b.iter().map(|b| b.lines()).sum::<usize>() < SMALL;
    let free = |b: &Vec<Arc<Block>>| b.iter().all(|b| b.is_thing() && grown_on(b, soil).is_none());
    let names: Vec<String> = out.iter().filter(|(_, b)| few(b) && free(b)).map(|b| b.0.clone()).collect();
    for n in names.iter().filter(|n| *n != REST) {
        let b = out.remove(n).unwrap();
        out.entry(REST.into()).or_default().extend(b);
    }
}
fn heading(b: &Block) -> Option<(String, String)> {
    let t = b.to_text();
    let line = |c: char| c == '-' || c == '=';
    let above = t.lines().take_while(|l| l.is_empty() || l.starts_with('#'));
    let l = above.map(|l| l.trim_start_matches(['#', ' '])).find(|l| l.starts_with(line))?;
    let l = l.trim_matches(|c: char| line(c) || c.is_whitespace());
    let name = slug(l.split([':', ',', '.', '(']).next()?);
    (!name.is_empty()).then(|| (name, slug(l)))
}
fn slug(t: &str) -> String {
    let mut s = String::new();
    for c in t.to_lowercase().chars() {
        match c {
            'ä' => s.push_str("ae"),
            'ö' => s.push_str("oe"),
            'ü' => s.push_str("ue"),
            'ß' => s.push_str("ss"),
            c if c.is_ascii_alphanumeric() => s.push(c),
            _ => s.push(' '),
        }
    }
    s.split_whitespace().take(4).collect::<Vec<_>>().join("_")
}

impl Project {
    pub fn format(&mut self, file: &str) -> Result<()> {
        ensure!(self.files.contains_key(file), "{file} is not open");
        self.edit(&format!("Format {file}"), |p| {
            let ids: Vec<ThingId> = p.things(file);
            for id in ids {
                let (k, key) = p.block(id).map(|b| (kind(b), b.key.clone())).unwrap();
                let plain: Vec<String> = p
                    .values(id)
                    .and_then(|v| v.as_object())
                    .into_iter()
                    .flatten()
                    .filter(|(n, v)| crate::schema::default(k, &key, n).is_some_and(|d| crate::schema::equal(&d, v)))
                    .map(|v| v.0.clone())
                    .collect();
                plain.iter().try_for_each(|n| p.unset(id, &crate::text::key(n)))?;
                let last = p.files[file].blocks.last().is_some_and(|b| b.id == id);
                p.change(id, |b| b.tidy(last))?;
            }
            Ok(())
        })
    }
}
