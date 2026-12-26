use super::{
    Entry, Outline,
    outline::{is_below, parent},
    stage::file_line,
};
use crate::{Item, Value, project::Project};
use anyhow::{Result, anyhow, bail, ensure};
use skald_core::scene::object::closest;

pub type Place = (String, u32);

impl Outline {
    pub fn find(&self, p: &Project, what: &str) -> Result<Vec<usize>> {
        let what = what.trim();
        ensure!(
            !what.is_empty(),
            "name an object: its path, car/*, car/**, tag:tree, model:lamp, has:light or file.toml:12"
        );
        if let Some((file, line)) = file_line(what) {
            return Ok(vec![self.at_line(p, file, line)?]);
        }
        if let Some(one) = self.exact(p, what)? {
            return Ok(vec![one]);
        }
        if let Some((kind @ ("tag" | "model" | "has"), word)) = what.split_once(':') {
            if kind == "has" {
                p.components.find(word).map_err(|text| anyhow!(text))?;
            }
            let hits: Vec<usize> = (0..self.all.len()).filter(|i| self.is(p, &self.all[*i], kind, word)).collect();
            ensure!(!hits.is_empty(), "nothing in {} matches '{what}'", self.stage);
            return Ok(hits);
        }
        let around = |end: &str| if what == &end[1..] { Some("") } else { what.strip_suffix(end) };
        match (around("/**"), around("/*")) {
            (Some(above), _) => self.below(p, above, true),
            (_, Some(above)) => self.below(p, above, false),
            _ => match self.short(what)? {
                Some(one) => Ok(vec![one]),
                None => Err(self.nothing(what)),
            },
        }
    }
    pub fn one(&self, p: &Project, what: &str) -> Result<usize> {
        match self.find(p, what)?[..] {
            [one] => Ok(one),
            ref all => bail!("'{what}' means {} objects, name one of them", all.len()),
        }
    }
    pub fn find_all(&self, p: &Project, what: &Value) -> Result<Vec<usize>> {
        let words: Vec<&str> = match what {
            Value::Array(all) => all.iter().filter_map(Value::as_str).collect(),
            _ => what.as_str().into_iter().collect(),
        };
        let mut out = vec![];
        for word in &words {
            let hits = match self.find(p, word) {
                Err(e) if !word.contains(',') => return Err(e),
                Err(_) => {
                    let parts = word.split(',').map(|w| self.find(p, w));
                    parts.collect::<Result<Vec<_>>>()?.concat()
                }
                Ok(hits) => hits,
            };
            hits.into_iter().for_each(|i| {
                if !out.contains(&i) {
                    out.push(i)
                }
            });
        }
        ensure!(!out.is_empty(), "name at least one object");
        Ok(out)
    }
    fn exact(&self, p: &Project, what: &str) -> Result<Option<usize>> {
        let path = what.strip_prefix('/').unwrap_or(what);
        ensure!(!path.is_empty() || self.stage.is_prefab(), "{} itself is no object, name one in it", self.stage);
        let hits: Vec<usize> = (0..self.all.len()).filter(|i| self.all[*i].path == path).collect();
        if hits.len() > 1 {
            let places = hits.iter().filter_map(|i| p.stands_at(self.all[*i].layers.first()?.id));
            let places: Vec<String> = places.map(|(file, line)| format!("{file}:{line}")).collect();
            bail!("the name '{path}' is used twice, say which one you mean: {}", places.join(" or "));
        }
        if hits.is_empty() && what.starts_with('/') && !path.ends_with('*') {
            return Err(self.nothing(what));
        }
        Ok(hits.first().copied())
    }
    fn short(&self, what: &str) -> Result<Option<usize>> {
        let end = format!("/{what}");
        let hits: Vec<usize> = (0..self.all.len()).filter(|i| self.all[*i].path.ends_with(&end)).collect();
        if hits.len() > 1 {
            let some: Vec<&str> = hits.iter().take(4).map(|i| self.all[*i].path.as_str()).collect();
            let more = if hits.len() > 4 { ", …" } else { "" };
            bail!("'{what}' can be {}{more}. Write the whole path", some.join(", "));
        }
        Ok(hits.first().copied())
    }
    fn below(&self, p: &Project, above: &str, deep: bool) -> Result<Vec<usize>> {
        let base = above.strip_prefix('/').unwrap_or(above);
        let known = match self.exact(p, base) {
            _ if base.is_empty() => None,
            Ok(None) => self.short(base)?,
            found => found?,
        };
        let base = known.map_or(base, |i| self.all[i].path.as_str());
        let fits = |e: &Entry| is_below(&e.path, base) && (deep || parent(&e.path) == base);
        let hits: Vec<usize> = (0..self.all.len()).filter(|i| fits(&self.all[*i])).collect();
        if hits.is_empty() && known.is_none() && !base.is_empty() {
            return Err(self.nothing(base));
        }
        ensure!(!hits.is_empty(), "there is nothing below '{}'", if base.is_empty() { "/" } else { base });
        Ok(hits)
    }
    fn is(&self, p: &Project, entry: &Entry, kind: &str, word: &str) -> bool {
        let full = p.full(entry);
        match kind {
            "tag" => {
                let tags = full.own.get("tags").and_then(Value::as_array);
                tags.is_some_and(|t| t.iter().any(|t| t == word))
            }
            "model" => {
                let name = full.components.get("model").and_then(|m| m.get("name")?.as_str());
                name.is_some_and(|n| n == word || n.strip_suffix(word).is_some_and(|front| front.ends_with('/')))
            }
            _ => p.components.find(word).is_ok_and(|c| full.components.contains_key(&p.components.word(c))),
        }
    }
    fn at_line(&self, p: &Project, file: &str, line: u32) -> Result<usize> {
        let files = p.stage_files(&self.stage);
        let end = format!("/{file}");
        let Some(file) = files.iter().find(|f| *f == file || f.ends_with(&end)) else {
            bail!("{} has no file '{file}'. Its files: {}", self.stage, files.join(", "));
        };
        let blocks = p.files.get(file).map(|f| f.blocks.as_slice()).unwrap_or_default();
        let (mut first, at) = (0, line.saturating_sub(1) as usize);
        for (i, block) in blocks.iter().enumerate() {
            let next = first + block.lines() + usize::from(i + 1 == blocks.len());
            if (first..next).contains(&at) {
                let hit = self.all.iter().position(|e| block.is_thing() && e.own() == Some(block.id));
                return hit.ok_or_else(|| anyhow!("{file}:{line} is not part of an object"));
            }
            first = next;
        }
        bail!("{file} has only {first} lines")
    }
    pub(super) fn nothing(&self, what: &str) -> anyhow::Error {
        let word = what.strip_prefix('/').unwrap_or(what);
        let paths = || self.all.iter().map(|e| e.path.as_str()).filter(|p| !p.is_empty());
        let near = closest(word, paths()).or_else(|| closest(word, self.all.iter().map(|e| e.name())));
        match near.filter(|n| !n.is_empty()) {
            Some(near) => anyhow!("there is no object '{word}' in {}, did you mean '{near}'?", self.stage),
            None => anyhow!("there is no object '{word}' in {}. List them with: skald object list", self.stage),
        }
    }
}
impl Project {
    pub fn items_of(&self, scene: &str, what: &Value) -> Result<Vec<Item>> {
        if let Some(all) = self.objects(&format!("scenes/{scene}.toml")).filter(|all| !all.is_old()) {
            let hits = all.outline.find_all(self, what)?;
            return Ok(hits.into_iter().filter_map(|i| self.object_item(&all, i)).collect());
        }
        let words: Vec<&str> = match what {
            Value::Array(all) => all.iter().filter_map(Value::as_str).collect(),
            _ => what.as_str().into_iter().collect(),
        };
        self.address(scene, &words.join(","))
    }
    pub(super) fn stands_at(&self, id: crate::ThingId) -> Option<Place> {
        Some((self.at(id)?.0.to_string(), self.line(id)?))
    }
}
