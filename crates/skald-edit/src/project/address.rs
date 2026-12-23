//! Dinge mit Worten ansprechen, wie auf der Kommandozeile: `held`, `env`, `rocks.toml:120`, `tag:fels`, `kind:light`.
use super::{Project, query::text};
use crate::{Item, ThingId};
use anyhow::{Result, bail, ensure};

impl Project {
    /// Alles in einer Szene, was `what` meint. Mehrere Angaben mit Komma getrennt.
    ///
    /// - ein Name: das Ding, das so heißt
    /// - `datei:zeile`: das Ding oder die Zeile eines `[[place]]`, die dort steht. Die Datei darf gekürzt sein: `rocks.toml`
    /// - `tag:`, `model:`, `kind:`, `group:`, `file:`, `prefab:` mit einem Wert dahinter: alle, auf die es zutrifft
    /// - `env`, `camera`, `fire`, oder `top` für die Schlüssel darüber
    /// - `*`: alles
    pub fn address(&self, scene: &str, what: &str) -> Result<Vec<Item>> {
        let mut out = vec![];
        for w in what.split(',').map(str::trim).filter(|w| !w.is_empty()) {
            let new = self.one(scene, w)?;
            out.extend(new.into_iter().filter(|i| !out.contains(i)).collect::<Vec<_>>());
        }
        ensure!(!out.is_empty(), "name a thing: a name, file:line, or tag:, model:, kind:, group: with a value");
        Ok(out)
    }
    fn one(&self, scene: &str, w: &str) -> Result<Vec<Item>> {
        let main = format!("scenes/{scene}.toml");
        if let Some(id) = self.find(scene, w) {
            return Ok(vec![id.into()]);
        }
        let table = if w == "top" { self.root(&main) } else { self.table(&main, w).filter(|_| !w.is_empty()) };
        if let Some(id) = table {
            return Ok(vec![id.into()]);
        }
        let all = || self.scene(scene).into_iter();
        if w == "*" {
            return Ok(all().map(|i| i.into()).collect());
        }
        if let Some((k, v)) = w.split_once(':') {
            if let Ok(line) = v.parse::<u32>() {
                return Ok(vec![self.at_line(scene, k, line)?]);
            }
            let hit = |id: &ThingId| self.is(*id, k, v);
            ensure!(
                ["tag", "model", "kind", "group", "file", "prefab"].contains(&k),
                "'{w}': use tag:, model:, kind:, group:, file:, prefab: or file.toml:line"
            );
            let v: Vec<Item> = all().filter(hit).map(|i| i.into()).collect();
            ensure!(!v.is_empty(), "nothing in the scene '{scene}' matches '{w}'");
            return Ok(v);
        }
        bail!("the scene '{scene}' has nothing called '{w}'. Unnamed things: file.toml:line, or tag:, model:, kind:")
    }
    fn is(&self, id: ThingId, k: &str, v: &str) -> bool {
        let Some(b) = self.block(id) else { return false };
        let has = |k: &str| b.values().get(k).and_then(|t| t.as_array()).is_some_and(|t| t.iter().any(|t| t == v));
        match k {
            "tag" => has("tags"),
            "model" => {
                let row = |l: &crate::text::Line| l.words().any(|w| w == v);
                text(b, "model") == v || has("models") || b.rows().is_some_and(|r| r.rows().any(row))
            }
            "kind" => b.key == v,
            "group" => text(b, "group") == v || text(b, "group").strip_prefix(v).is_some_and(|r| r.starts_with('/')),
            "prefab" => text(b, "prefab") == v,
            _ => self.at(id).is_some_and(|(f, _)| f.ends_with(v)),
        }
    }
    /// Ding oder Zeile an einer Stelle im Text
    pub fn at_line(&self, scene: &str, file: &str, line: u32) -> Result<Item> {
        let open: Vec<&str> = self.files().filter(|f| *f == file || f.ends_with(&format!("/{file}"))).collect();
        let own = self.scene_files(scene);
        let Some(f) = open.iter().find(|f| own.iter().any(|o| o == *f)).or(open.first()) else {
            bail!("the scene '{scene}' has no file '{file}'. Its files: {}", own.join(", "));
        };
        let (mut first, at) = (0, line.saturating_sub(1) as usize);
        for b in &self.files[*f].blocks {
            let end = first + b.lines();
            if (first..end).contains(&at) {
                ensure!(b.is_thing(), "{f}:{line} is a comment between things");
                let row = b.rows().and_then(|r| r.lines().nth(at.checked_sub(first + b.above_rows())?));
                let row = row.filter(|l| l.is_row()).map(|l| l.id);
                return Ok(Item { thing: b.id, row });
            }
            first = end;
        }
        bail!("{f} has only {first} lines")
    }
}
