//! Umbenennen, kopieren, verschieben, löschen.
use super::{super::Project, Named, Use, script_of};
use crate::{
    Item, ThingId, json,
    text::{Block, Path, Row, key, line},
};
use anyhow::{Context, Result, bail, ensure};
use std::sync::Arc;

impl Project {
    /// `uses`: die Stellen aus [`Self::uses`], an denen danach der neue Name stehen soll. Mit einem `/` im Namen kommt
    /// es in einen Ordner. Dinge in den Dateien behalten ihre Nummern
    pub fn rename_asset(&mut self, what: Named, from: &str, to: &str, uses: &[Use]) -> Result<()> {
        what.check(to)?;
        ensure!(from != to, "The {} has this name already", what.title());
        self.may_move(what, from)?;
        self.edit(&format!("Rename {from} to {to}"), |p| {
            p.is_free(what, to)?;
            // Was zu ihm gehört, steht fest, bevor sich darin etwas ändert
            let files = p.files_of(what, from)?;
            p.say(what, to, uses)?;
            if what == Named::Material {
                return p.relabel(from, to);
            }
            files.iter().try_for_each(|f| p.shift(f, &moved(what, f, from, to)))
        })
    }
    /// Eine Kopie. Wer das Vorbild benutzt, bleibt bei ihm
    pub fn copy_asset(&mut self, what: Named, from: &str, to: &str) -> Result<()> {
        what.check(to)?;
        self.edit(&format!("Copy {from} to {to}"), |p| {
            p.is_free(what, to)?;
            if what == Named::Material {
                let (file, ids) = p.material(from)?;
                let text: String = ids.iter().filter_map(|id| p.block(*id)).map(|b| b.to_text()).collect();
                return p.insert(&file, ids.last().copied(), &renamed(&text, from, to)?).map(drop);
            }
            for f in p.files_of(what, from)? {
                let (text, new) = (p.now(&f).with_context(|| format!("{f} is missing"))?, moved(what, &f, from, to));
                p.create(&new)?;
                p.set_text(&new, &text)?;
            }
            let root = p.root(&format!("scenes/{to}.toml")).filter(|_| what == Named::Scene);
            if let Some(r) = root.filter(|r| p.get(*r, "script") == Some(json!(script_of(from)))) {
                p.set(r, "script", json!(script_of(to)))?;
            }
            Ok(())
        })
    }
    /// Löschen. `instead`: was an den Stellen `uses` danach stehen soll, sonst nennen sie etwas, das es nicht gibt
    pub fn delete_asset(&mut self, what: Named, name: &str, instead: Option<&str>, uses: &[Use]) -> Result<()> {
        self.may_move(what, name)?;
        self.edit(&format!("Delete the {} {name}", what.title()), |p| {
            let files = p.files_of(what, name)?;
            if what == Named::Scene {
                p.open("game.toml")?;
            }
            let out = what == Named::Scene && p.left_out().iter().any(|s| s == name);
            if let Some(to) = instead {
                ensure!(to != name, "Choose another {} to use instead", what.title());
                // Am Modell heißt es weiter so, gleich womit man es anstreicht
                let uses: Vec<Use> = uses.iter().filter(|u| !u.is_slot()).cloned().collect();
                p.say(what, to, &uses)?;
            }
            if what == Named::Material {
                let ids: Vec<Item> = p.material(name)?.1.into_iter().map(Item::from).collect();
                return p.delete(&ids);
            }
            if out {
                let still = p.left_out().iter().any(|s| s == name);
                p.bring(if still { name } else { instead.unwrap_or(name) }, true)?;
            }
            if what == Named::Scene {
                let start = p.root("game.toml").and_then(|r| p.get(r, "start"));
                ensure!(
                    start != Some(json!(name)),
                    "The game begins in the scene {name}, let it begin in another first"
                );
            }
            for f in files {
                p.open(&f)?;
                p.empty(&f);
            }
            Ok(())
        })
    }
    /// Ein Material in eine andere Datei bringen: `materials.toml` oder `materials/<name>.toml`
    pub fn move_material(&mut self, name: &str, file: &str) -> Result<()> {
        let good = file == "materials.toml" || file.starts_with("materials/") && file.ends_with(".toml");
        ensure!(good, "Materials stand in materials.toml or in a file like materials/walls.toml");
        self.edit(&format!("Move {name} to {file}"), |p| {
            let (now, ids) = p.material(name)?;
            ensure!(now != file, "{name} is in {file} already");
            p.open_or_create(file)?;
            p.move_to(&ids, file, None)
        })
    }
    /// Datei eines Materials und seine Stücke darin. Meist ist es eines
    pub fn material(&mut self, name: &str) -> Result<(String, Vec<ThingId>)> {
        for f in self.material_files() {
            if !self.now(&f).is_some_and(|t| t.contains(name)) {
                continue;
            }
            self.open(&f)?;
            let b = self.files[&f].blocks.iter().filter(|b| b.is_thing() && b.key == name);
            let ids: Vec<ThingId> = b.map(|b| b.id).collect();
            if !ids.is_empty() {
                return Ok((f, ids));
            }
        }
        bail!("No materials file of this game has a table [{name}]")
    }
    /// Alle Dateien mit Materialien, die es gibt, `materials.toml` zuerst
    pub fn material_files(&self) -> Vec<String> {
        let mut all = self.below("materials");
        all.extend(self.files().filter(|f| f.starts_with("materials/")).map(String::from));
        all.sort();
        all.dedup();
        let main = "materials.toml".to_string();
        std::iter::once(main).filter(|f| self.now(f).is_some()).chain(all).collect()
    }

    /// Ein Skript, das zu einer Szene gehört, geht nur mit ihr
    fn may_move(&self, what: Named, name: &str) -> Result<()> {
        let bound =
            what == Named::Script && self.now(&format!("scenes/{name}.toml")).is_some() && self.brings_script(name);
        ensure!(
            !bound,
            "This is the script of the scene {name} and goes where the scene goes, change the scene instead"
        );
        Ok(())
    }
    fn is_free(&mut self, what: Named, name: &str) -> Result<()> {
        let there = match what.file(name) {
            Some(f) => self.now(&f).is_some(),
            None => self.material(name).is_ok(),
        };
        let parts = what == Named::Scene && !self.parts_of(name).is_empty();
        ensure!(!there && !parts, "There is already a {} called {name}", what.title());
        Ok(())
    }
    fn parts_of(&self, scene: &str) -> Vec<String> {
        let dir = format!("scenes/{scene}");
        let mut all = self.below(&dir);
        all.extend(self.files().filter(|f| f.strip_prefix(&dir).is_some_and(|r| r.starts_with('/'))).map(String::from));
        all.sort();
        all.dedup();
        all
    }
    /// Alle Dateien, die dazugehören. Bei einem Material keine: Es teilt sich seine
    fn files_of(&self, what: Named, name: &str) -> Result<Vec<String>> {
        let Some(main) = what.file(name) else { return Ok(vec![]) };
        ensure!(self.now(&main).is_some(), "There is no {} called {name}", what.title());
        let mut all = vec![main];
        if what == Named::Scene {
            all.extend(self.parts_of(name));
            all.extend(self.brings_script(name).then(|| script_of(name)));
        }
        Ok(all)
    }
    fn relabel(&mut self, from: &str, to: &str) -> Result<()> {
        let (file, ids) = self.material(from)?;
        self.touch(&file);
        for b in &mut self.files.get_mut(&file).context("not open")?.blocks {
            if ids.contains(&b.id) {
                *b = Arc::new(Block::new(b.id, to, b.list, &renamed(&b.to_text(), from, to)?));
            }
        }
        Ok(())
    }
    /// Eine Datei unter anderem Namen, mit denselben Dingen
    fn shift(&mut self, from: &str, to: &str) -> Result<()> {
        self.open(from)?;
        self.create(to)?;
        let blocks = self.empty(from);
        self.files.get_mut(to).context("not open")?.blocks = blocks;
        Ok(())
    }
    /// Eine einzelne Datei löschen, z. B. einen Shader. Wer sie noch nennt, meldet danach einen Fehler
    pub fn remove_file(&mut self, file: &str) -> Result<()> {
        self.edit(&format!("Delete {file}"), |p| {
            p.open(file)?;
            p.empty(file);
            Ok(())
        })
    }
    /// Von einer Datei nichts übrig lassen. Von der Platte verschwindet sie beim Speichern
    fn empty(&mut self, file: &str) -> Vec<Arc<Block>> {
        self.touch(file);
        let Some(f) = self.files.get_mut(file) else { return vec![] };
        let blocks = std::mem::take(&mut f.blocks);
        if f.disk.is_none() {
            self.files.remove(file);
        }
        blocks
    }
}
/// Wohin diese Datei mitzieht
fn moved(what: Named, file: &str, from: &str, to: &str) -> String {
    if what == Named::Scene && file == script_of(from) {
        return script_of(to);
    }
    let part = file.strip_prefix(&format!("scenes/{from}/")).filter(|_| what == Named::Scene);
    part.map(|p| format!("scenes/{to}/{p}")).or_else(|| what.file(to)).unwrap_or_else(|| file.into())
}
/// Text eines Materials mit einem anderen Namen in `[gold]`, `[gold.a]`, …
fn renamed(text: &str, from: &str, to: &str) -> Result<String> {
    let (mut out, mut at) = (String::with_capacity(text.len()), 0);
    while at < text.len() {
        let (row, end) = line(text, at);
        let l = &text[at..end];
        at = end;
        let Row::Header { path, .. } = row else {
            out.push_str(l);
            continue;
        };
        let parts = Path::parse(path)?;
        if parts.first() != from {
            out.push_str(l);
            continue;
        }
        let new = [to].into_iter().chain(parts.parts().iter().skip(1).map(String::as_str));
        out.push_str(&l.replacen(path, &new.map(key).collect::<Vec<_>>().join("."), 1));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_header_of_a_material_changes_and_nothing_else() {
        let t = "# gold\n[gold] # gold\nspecial = \"gold\"\n[gold.a]\nset = \"gold\"\n[ gold . \"b c\" ]\n";
        let want = "# gold\n[brass] # gold\nspecial = \"gold\"\n[brass.a]\nset = \"gold\"\n[brass.\"b c\"]\n";
        assert_eq!(renamed(t, "gold", "brass").unwrap(), want);
    }
    #[test]
    fn a_scene_takes_its_parts_and_its_script_along() {
        let to = |f: &str| moved(Named::Scene, f, "mill", "barn");
        assert_eq!(to("scenes/mill.toml"), "scenes/barn.toml");
        assert_eq!(to("scenes/mill/in/wood.toml"), "scenes/barn/in/wood.toml");
        assert_eq!(to("scripts/mill.luau"), "scripts/barn.luau");
        assert_eq!(moved(Named::Prefab, "prefabs/a/b.toml", "a/b", "c"), "prefabs/c.toml");
    }
}
