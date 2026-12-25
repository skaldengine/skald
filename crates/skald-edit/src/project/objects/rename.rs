use super::{
    Outline, Stage,
    names::{Move, mapped, paths},
    outline::{join, parent},
    relocate::Moved,
};
use crate::{
    Value, json,
    project::Project,
    text::{Path, Style},
};
use anyhow::{Result, ensure};
use std::collections::BTreeSet;

impl Project {
    pub(super) fn relocate(&mut self, before: &Outline, moves: &[Move], out: &mut Moved) -> Result<()> {
        let moves: Vec<Move> = moves.iter().filter(|m| m.from != m.to).cloned().collect();
        if moves.is_empty() {
            return Ok(());
        }
        let mut jobs = vec![(before.clone(), before.clone(), moves.clone())];
        for (user, whole) in self.user_outlines(&before.stage)? {
            let mut own: Vec<Move> = vec![];
            for entry in &whole.all {
                let hit = moves.iter().find(|m| entry.layers.iter().any(|l| l.part.is_empty() && Some(l.id) == m.id));
                if let Some((m, front)) = hit.and_then(|m| Some((m, entry.path.strip_suffix(&m.from)?))) {
                    own.push(Move { id: None, from: entry.path.clone(), to: format!("{front}{}", m.to), alone: false });
                }
            }
            jobs.push((user, whole, own));
        }
        for (_, whole, moves) in &jobs {
            self.rename_in(whole, moves)?;
        }
        for (outline, _, moves) in &jobs {
            let (told, warnings) = self.adapt(outline, moves)?;
            out.references.extend(told);
            out.warnings.extend(warnings);
        }
        let after = self.outline(&before.stage);
        out.scripts = self.scripts_with(&moves, &paths(before), &paths(&after));
        Ok(())
    }
    pub(super) fn user_outlines(&mut self, of: &Stage) -> Result<Vec<(Outline, Outline)>> {
        if !of.is_prefab() {
            return Ok(vec![]);
        }
        let users = self.users(std::slice::from_ref(of));
        for stage in &users {
            self.stage_files(stage).iter().try_for_each(|f| self.open(f))?;
        }
        self.open_prefabs()?;
        Ok(users.iter().map(|stage| (self.outline(stage), self.outline_of(stage, true))).collect())
    }
    fn rename_in(&mut self, outline: &Outline, moves: &[Move]) -> Result<()> {
        for entry in &outline.all {
            let Some(id) = entry.own() else { continue };
            let twin = moves.iter().any(|m| m.from == entry.path && m.id.is_some_and(|i| i != id));
            let new = if twin { entry.path.clone() } else { mapped(&entry.path, moves) };
            if new != entry.path {
                self.change(id, |b| b.write(&Path::parse("name")?, Some(&json!(new)), Style::default()))?;
            }
            let parts = self.values(id).and_then(|v| v.get("set")?.as_object()).into_iter().flatten();
            let parts: Vec<String> = parts.map(|(k, _)| k.clone()).collect();
            let inside = |part: &str| {
                let to = mapped(&join(&entry.path, part), moves);
                let rest = if entry.path.is_empty() {
                    Some(to.as_str())
                } else {
                    to.strip_prefix(&entry.path)?.strip_prefix('/')
                };
                rest.filter(|r| *r != part).map(String::from)
            };
            for part in parts {
                if let Some(to) = inside(&part) {
                    let way = |p: String| ["set".to_string(), p];
                    self.change(id, |b| b.rename(&way(part.clone()), &way(to)))?;
                }
            }
            let without = self.values(id).and_then(|v| v.get("without")?.as_array()).cloned().unwrap_or_default();
            for (i, part) in without.iter().enumerate() {
                if let Some(to) = part.as_str().and_then(inside) {
                    let way = ["without".to_string(), i.to_string()];
                    self.change(id, |b| b.write(&Path::from(&way[..]), Some(&json!(to)), Style::default()))?;
                }
            }
        }
        Ok(())
    }
    fn scripts_with(&self, moves: &[Move], old: &BTreeSet<&str>, new: &BTreeSet<&str>) -> Vec<Value> {
        let moved: Vec<&str> = old.iter().copied().filter(|p| mapped(p, moves) != **p).collect();
        let means = |path: &str, word: &str| path == word || path.strip_suffix(word).is_some_and(|f| f.ends_with('/'));
        let lost = |word: &str| {
            let word = word.strip_prefix('/').unwrap_or(word);
            !word.is_empty() && moved.iter().any(|p| means(p, word)) && !new.iter().any(|p| means(p, word))
        };
        let mut out = vec![];
        for file in self.every_text().into_iter().filter(|f| f.ends_with(".luau") && !f.starts_with("packages/")) {
            let text = self.now(&file).unwrap_or_default();
            for (i, line) in text.lines().enumerate() {
                let code = line.split("--").next().unwrap_or_default();
                if code.split(['"', '\'']).skip(1).step_by(2).any(lost) {
                    out.push(json!({ "file": file, "line": i + 1, "text": line.trim() }));
                }
            }
        }
        out.truncate(50);
        out
    }
    pub(crate) fn rename_object(&mut self, stage: &Stage, what: &str, name: &str) -> Result<Moved> {
        ensure!(!name.trim().is_empty(), "the new name is empty");
        ensure!(
            !name.contains('/'),
            "a name has no /. Another parent is given with: skald object move WHAT --to PARENT"
        );
        let outline = self.outline(stage);
        let entry = &outline.all[outline.one(self, what)?];
        let id = self.own_block(&outline, entry)?;
        let to = join(parent(&entry.path), name);
        ensure!(to == entry.path || outline.at(&to).is_none(), "there is already an object '{to}'");
        self.call(&format!("Rename {} to {name}", entry.name()));
        let mut out = Moved { paths: vec![to.clone()], ..Moved::default() };
        let moved = Move { id: Some(id), from: entry.path.clone(), to, alone: twice(&outline, &entry.path) };
        self.relocate(&outline, &[moved], &mut out)?;
        Ok(out)
    }
}
pub(super) fn twice(outline: &Outline, path: &str) -> bool {
    outline.all.iter().filter(|e| e.path == path).count() > 1
}
