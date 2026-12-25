//! Dinge anlegen, verdoppeln, löschen, umstellen und in andere Dateien oder Gruppen bringen.
use super::{
    Project, fresh,
    query::{kind, text},
};
use crate::{
    Item, Kind, RowId, ThingId, ThingKind, Value, json, schema,
    text::{Block, Path, key, sections, write_value},
};
use anyhow::{Context, Result, bail, ensure};
use skald_core::scene::Column;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

impl Project {
    /// Neues Ding in einer geöffneten Datei. `values` ist seine Tabelle, z. B. `json!({"model": "rock", "pos": [0, 0, 0]})`.
    /// `after`: hinter diesem Ding (hinter der Wurzel heißt: ganz vorn), sonst am Ende der Datei.
    /// Werte, die der Vorgabe entsprechen, werden nicht hingeschrieben.
    pub fn add(&mut self, file: &str, kind: ThingKind, values: Value, after: Option<ThingId>) -> Result<ThingId> {
        ensure!(values.is_object(), "a thing needs a table of values");
        let mut v = values;
        let skip = |k: &str, v: &Value| {
            let usual = || schema::default(Kind::Thing(kind), kind.key(), k).filter(|_| kind != ThingKind::Object);
            v.is_null() || usual().is_some_and(|d| schema::equal(&d, v))
        };
        v.as_object_mut().unwrap().retain(|k, v| !skip(k, v));
        self.edit(&format!("Add {}", kind.key()), |p| p.insert(file, after, &write_table(kind.key(), true, &v)))
    }
    /// Eine eigene Tabelle anlegen: `add_table("materials.toml", "gold", false, …)`, `[env]`, oder mit `list` ein `[[shot]]`
    pub fn add_table(&mut self, file: &str, name: &str, list: bool, values: Value) -> Result<ThingId> {
        ensure!(list || self.table(file, name).is_none(), "{file} already has a [{name}]");
        self.edit(&format!("Add {name}"), |p| p.insert(file, None, &write_table(name, list, &values)))
    }
    /// Text mit genau einem Ding einsetzen, z. B. aus der Zwischenablage
    pub fn insert(&mut self, file: &str, after: Option<ThingId>, text: &str) -> Result<ThingId> {
        let toml = crate::text::is_toml(file);
        let new = if toml { crate::text::pieces(text, || ThingId(1))? } else { sections(file, text, || ThingId(1)) };
        let mut own = new.iter().filter(|b| !b.key.is_empty());
        let (Some(b), None) = (own.next(), own.next()) else { bail!("the text has to contain exactly one table") };
        self.edit("Insert", |p| {
            let b = b.with_id(fresh(&mut p.next));
            p.put(file, after, vec![Arc::new(b)])
        })
        .map(|v| v[0])
    }
    /// Kopien gleich hinter den Vorbildern. Namen bekommen eine Nummer, damit jeder nur einmal vorkommt.
    pub fn duplicate(&mut self, items: &[Item]) -> Result<Vec<Item>> {
        self.edit(&format!("Duplicate {}", count(items.len())), |p| {
            let mut out = vec![];
            for i in items {
                if let Some(r) = i.row {
                    let l =
                        p.block(i.thing).and_then(|b| b.rows()?.get(r)).context("the row does not exist any more")?;
                    let text = l.words().collect::<Vec<_>>().join(" ");
                    let new = p.add_lines(i.thing, Some(r), &[text])?;
                    out.push(Item::row(i.thing, new[0]));
                    continue;
                }
                let (file, _) = p.need(i.thing)?;
                let b = p.block(i.thing).unwrap().clone();
                ensure!(b.list, "[{}] can exist only once", b.key);
                let id = fresh(&mut p.next);
                let name = p.free_name(&file, text(&b, "name"));
                p.put(&file, Some(i.thing), vec![Arc::new(b.with_id(id))])?;
                if !name.is_empty() {
                    p.set(id, "name", json!(name))?;
                }
                out.push(id.into());
            }
            Ok(out)
        })
    }
    /// Dinge und einzelne Zeilen löschen. Ein `[[place]]`, dem dadurch alle Zeilen fehlen, geht mit.
    pub fn delete(&mut self, items: &[Item]) -> Result<()> {
        self.edit(&format!("Delete {}", count(items.len())), |p| {
            let mut whole: BTreeSet<ThingId> = items.iter().filter(|i| i.row.is_none()).map(|i| i.thing).collect();
            let mut rows: BTreeMap<ThingId, BTreeSet<RowId>> = BTreeMap::new();
            for i in items.iter().filter(|i| !whole.contains(&i.thing)) {
                rows.entry(i.thing).or_default().extend(i.row);
            }
            for (id, gone) in rows {
                p.delete_rows(id, &gone)?;
                if p.rows(id).is_empty() {
                    whole.insert(id);
                }
            }
            p.take(&whole).map(drop)
        })
    }
    /// Dinge in eine andere geöffnete Datei oder an eine andere Stelle bringen. `after` wie bei [`Self::add`].
    /// Ihre Reihenfolge untereinander bleibt.
    pub fn move_to(&mut self, ids: &[ThingId], file: &str, after: Option<ThingId>) -> Result<()> {
        ensure!(after.is_none_or(|a| !ids.contains(&a)), "a thing cannot stand behind itself");
        self.edit(&format!("Move {} to {file}", count(ids.len())), |p| {
            ensure!(p.files.contains_key(file), "{file} is not open");
            let part = file.matches('/').count() > 1 || file.starts_with("prefabs/");
            for b in ids.iter().filter_map(|id| p.block(*id)) {
                let head = kind(b) == Kind::Table && !b.list;
                ensure!(!part || !head, "[{}] belongs into the main file of the scene", b.key);
                let there = p.table(file, &b.key).is_some_and(|t| !ids.contains(&t));
                ensure!(!head || !there, "{file} already has a [{}]", b.key);
            }
            let all = p.take(&ids.iter().copied().collect())?;
            p.put(file, after, all).map(drop)
        })
    }
    /// In einen Ordner des Szenenbaums legen, `""`: in keinen
    pub fn set_group(&mut self, ids: &[ThingId], group: &str) -> Result<()> {
        self.edit(&format!("Group {}", count(ids.len())), |p| {
            ids.iter().try_for_each(|id| p.set(*id, "group", json!(group)))
        })
    }
    /// Eine Zeile eines `[[place]]` zu einem eigenen `[[entity]]` machen, das alles haben kann
    pub fn detach(&mut self, i: Item) -> Result<ThingId> {
        if i.row.is_none() {
            return Ok(i.thing);
        }
        self.edit("Detach", |p| {
            let (file, _) = p.need(i.thing)?;
            let mut v = p.values(i.thing).cloned().unwrap_or_default();
            let o = v.as_object_mut().context("not a table")?;
            o.remove("columns");
            let own = ["pos", "rot", "scale", "snow", "glow", "model"];
            for (k, w) in own.iter().filter_map(|k| Some((*k, p.get(i, k)?))) {
                o.insert(k.into(), w);
            }
            let id = p.add(&file, ThingKind::Entity, v, Some(i.thing))?;
            p.delete(&[i])?;
            Ok(id)
        })
    }
    /// Name, den in dieser Szene noch keiner hat: `lamp`, `lamp_2`, …
    pub fn free_name(&self, file: &str, name: &str) -> String {
        if name.is_empty() {
            return String::new();
        }
        let scene = file.strip_prefix("scenes/").map(|f| f.split(['/', '.']).next().unwrap_or(f));
        let files = scene.map_or_else(|| vec![file.to_string()], |s| self.scene_files(s));
        let all = files.iter().filter_map(|f| self.files.get(f)).flat_map(|f| &f.blocks);
        let used: BTreeSet<&str> = all.map(|b| text(b, "name")).collect();
        let stem = name.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_');
        let stem = if stem.is_empty() { name } else { stem };
        let more = (2..).map(|n| format!("{stem}_{n}"));
        std::iter::once(name.to_string()).chain(more).find(|n| !used.contains(n.as_str())).unwrap()
    }
    /// Stücke herausnehmen, in der Reihenfolge, in der sie standen
    pub(super) fn take(&mut self, ids: &BTreeSet<ThingId>) -> Result<Vec<Arc<Block>>> {
        let mut out = vec![];
        for file in self.files.keys().cloned().collect::<Vec<_>>() {
            let has = |b: &Arc<Block>| b.is_thing() && ids.contains(&b.id);
            if !self.files[&file].blocks.iter().any(has) {
                continue;
            }
            self.touch(&file);
            let b = &mut self.files.get_mut(&file).unwrap().blocks;
            ensure!(!has(&b[0]), "the top of a file cannot be removed or moved");
            let (gone, stay) = std::mem::take(b).into_iter().partition(has);
            *b = stay;
            out.extend::<Vec<_>>(gone);
        }
        ensure!(out.len() == ids.len(), "some of these things do not exist any more");
        Ok(out)
    }
    /// Stücke einsetzen, durch Leerzeilen getrennt
    pub(super) fn put(&mut self, file: &str, after: Option<ThingId>, new: Vec<Arc<Block>>) -> Result<Vec<ThingId>> {
        self.touch(file);
        let f = self.files.get_mut(file).with_context(|| format!("{file} is not open"))?;
        if f.is_gone() {
            // Hier gelöscht, aber noch nicht gespeichert: Sie entsteht neu
            f.blocks = super::file::File::empty(file, fresh(&mut self.next)).blocks;
        }
        let at = match after {
            Some(a) => f.position(a).with_context(|| format!("the thing to stand behind is not in {file}"))? + 1,
            None => f.blocks.len(),
        };
        self.put_at(file, at, new)
    }
    pub(super) fn put_at(&mut self, file: &str, at: usize, new: Vec<Arc<Block>>) -> Result<Vec<ThingId>> {
        self.touch(file);
        let f = self.files.get_mut(file).with_context(|| format!("{file} is not open"))?;
        let mut before = f.blocks[at - 1].to_text();
        if !before.is_empty() && !before.ends_with('\n') {
            before.push('\n');
            let mut b = (*f.blocks[at - 1]).clone();
            b.renew(&before);
            f.blocks[at - 1] = Arc::new(b);
        }
        let last = at == f.blocks.len();
        let (n, mut all) = (new.len(), vec![]);
        for (i, b) in new.into_iter().enumerate() {
            let old = b.to_text();
            let lead = if before.is_empty() || before.ends_with("\n\n") { "" } else { "\n" };
            let tail = if last && i + 1 == n { "\n" } else { "\n\n" };
            let t = format!("{lead}{}{tail}", old.trim_matches('\n'));
            let b = if t == old {
                b
            } else {
                let mut b = (*b).clone();
                b.renew(&t);
                Arc::new(b)
            };
            before = t;
            all.push(b);
        }
        let ids = all.iter().map(|b| b.id).collect();
        f.blocks.splice(at..at, all);
        Ok(ids)
    }
}
fn count(n: usize) -> String {
    if n == 1 { "1 thing".into() } else { format!("{n} things") }
}
/// Neue Tabelle als Text, Schlüssel in gewohnter Reihenfolge
pub(super) fn write_table(name: &str, list: bool, v: &Value) -> String {
    let mut keys: Vec<(&String, &Value)> = v.as_object().into_iter().flatten().filter(|v| !v.1.is_null()).collect();
    keys.sort_by_key(|k| schema::order(k.0));
    // `bus.music` ist `[bus.music]`, `pair."boot/stone"` behält seine Anführungszeichen
    let path = Path::parse(name)
        .map_or_else(|_| key(name), |p| p.parts().iter().map(|k| key(k)).collect::<Vec<_>>().join("."));
    let head = if list { format!("[[{path}]]\n") } else { format!("[{path}]\n") };
    keys.into_iter().fold(head, |t, (k, v)| t + &format!("{} = {}\n", key(k), write_value(v)))
}
/// Werte einer Zeile in der Reihenfolge der Spalten, hinten so kurz wie möglich
pub(super) fn row_words(all: &[Column], v: &BTreeMap<&str, String>, base: &[String]) -> Vec<String> {
    let need = 1 + all.iter().rposition(|c| matches!(c, Column::X | Column::Y | Column::Z)).unwrap_or(2);
    let mut w: Vec<String> = all.iter().zip(base).map(|(c, b)| v.get(c.name()).unwrap_or(b).clone()).collect();
    while w.len() > need && base.get(w.len() - 1) == w.last() {
        w.pop();
    }
    w
}
