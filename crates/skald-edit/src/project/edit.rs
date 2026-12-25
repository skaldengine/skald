//! Einzelne Werte ändern. Im Text ändert sich nur der Wert selbst.
use super::{Project, query::kind};
use crate::{
    Item, Kind, RowId, ThingId, Value, schema,
    text::{Block, Path},
};
use anyhow::{Context, Result, ensure};
use std::sync::Arc;

/// Wer einen Ort mit zwei Zahlen geschrieben hat oder eine Drehung mit einer, soll sie so wiederfinden
fn like(old: Option<&Value>, v: Value) -> Value {
    let zero = |v: &Value| v.as_f64() == Some(0.0);
    match (old, v.as_array().map(Vec::as_slice)) {
        (Some(Value::Array(o)), Some([x, y, z])) if o.len() == 2 && zero(z) => crate::json!([x, y]),
        (Some(Value::Number(_)), Some([x, y, z])) if zero(x) && zero(y) => z.clone(),
        _ => v,
    }
}

impl Project {
    fn by_value(&self, id: ThingId) -> Result<()> {
        let screen = self.at(id).map(|(f, _)| f).filter(|f| f.starts_with("screens/"));
        ensure!(
            screen.is_none(),
            "{} is a screen, its values are not set one by one here: change its text, in a program with \
             skald_screen::change and Project::set_text",
            screen.unwrap_or_default()
        );
        Ok(())
    }
    /// Einen Wert setzen. Ist es die Vorgabe der Engine, verschwindet der Schlüssel stattdessen aus dem Text.
    /// Fehlende Tabellen auf dem Weg entstehen: `set(id, "light.power", json!(3))` gibt dem Ding ein Licht.
    pub fn set(&mut self, i: impl Into<Item>, path: &str, v: Value) -> Result<()> {
        let i = i.into();
        self.by_value(i.thing)?;
        if v.is_null() {
            return self.unset(i, path);
        }
        if i.is_part() {
            return self.edit(&format!("Set {path}"), |p| p.write_part(i, path, v));
        }
        self.edit(&format!("Set {path}"), |p| {
            if let Some(r) = i.row {
                return p.set_row(i.thing, r, path, &v);
            }
            let v = like(p.get(i, path).as_ref(), v);
            let b = p.block(i.thing).context("the thing does not exist any more")?;
            let (k, key) = (kind(b), b.key.clone());
            let keeps = matches!(key.as_str(), "object" | "root");
            let inherited = !keeps && schema::default(k, &key, path).filter(|d| schema::equal(d, &v)).is_some();
            let whole = path.split('.').next_back().is_some_and(|l| l.parse::<usize>().is_err());
            let known = Path::parse(path)?;
            if matches!(k, Kind::Thing(crate::ThingKind::Place | crate::ThingKind::Prefab)) {
                ensure!(known.first() != "rows", "change the rows of a [[place]] with add_rows, set and delete");
            }
            p.change(i.thing, |b| b.set(&known, if inherited && whole { None } else { Some(&v) }))
        })
    }
    /// Einen Eintrag in eine Liste einfügen: `insert_item(shot, "key", 2, …)`. Ihre Form im Text bleibt
    pub fn insert_item(&mut self, i: ThingId, path: &str, nr: usize, v: Value) -> Result<()> {
        self.by_value(i)?;
        self.edit(&format!("Insert into {path}"), |p| p.change(i, |b| b.insert(&Path::parse(path)?, nr, &v)))
    }
    /// Einen Eintrag als eigene Tabelle einsetzen, auch wenn es noch keinen gibt: `insert_table(gold, "layers", 0, …)`
    pub fn insert_table(&mut self, i: ThingId, path: &str, nr: usize, v: Value) -> Result<()> {
        // Steht die Liste schon in einer Zeile, bleibt sie dort
        if self.get(i, path).is_some() {
            return self.insert_item(i, path, nr, v);
        }
        self.by_value(i)?;
        self.edit(&format!("Insert into {path}"), |p| p.change(i, |b| b.insert_table(&Path::parse(path)?, nr, &v)))
    }
    /// Einen Eintrag einer Liste verschieben, mit seinen Kommentaren
    pub fn move_item(&mut self, i: ThingId, path: &str, from: usize, to: usize) -> Result<()> {
        self.by_value(i)?;
        self.edit(&format!("Move in {path}"), |p| p.change(i, |b| b.shift(&Path::parse(path)?, from, to)))
    }
    /// Schlüssel aus dem Text nehmen, es gilt wieder die Vorgabe
    pub fn unset(&mut self, i: impl Into<Item>, path: &str) -> Result<()> {
        let i = i.into();
        self.by_value(i.thing)?;
        if i.is_part() {
            return self.edit(&format!("Reset {path}"), |p| p.clear_part(i, path));
        }
        self.edit(&format!("Reset {path}"), |p| match i.row {
            Some(r) => p.unset_row(i.thing, r, path),
            None => p.change(i.thing, |b| b.set(&Path::parse(path)?, None)),
        })
    }
    /// Denselben Wert für viele, ein Schritt
    pub fn set_all(&mut self, items: &[Item], path: &str, v: Value) -> Result<()> {
        self.edit(&format!("Set {path} of {} things", items.len()), |p| {
            items.iter().try_for_each(|i| p.set(*i, path, v.clone()))
        })
    }
    /// Text eines Dings mitsamt seinen Kommentaren
    pub fn source(&self, id: ThingId) -> Option<String> {
        self.block(id).map(|b| b.to_text())
    }
    /// Dasselbe für ein `[[place]]`, aber nur mit diesen Zeilen
    pub fn source_rows(&self, id: ThingId, rows: &[RowId]) -> Option<String> {
        let mut b = Block::clone(self.block(id)?);
        let mut all = b.rows()?.clone();
        all.edit(|_| None, |l| !rows.contains(&l.id));
        b.set_rows(all);
        Some(b.to_text())
    }
    /// Text eines Dings ersetzen, für ein Textfeld im Editor. Er muss genau eine Tabelle desselben Namens enthalten.
    pub fn set_source(&mut self, id: ThingId, text: &str) -> Result<()> {
        self.edit("Edit text", |p| {
            let b = p.block(id).context("the thing does not exist any more")?;
            if b.is_plain() {
                // Aus einem Knoten dürfen mehrere werden
                let (file, i) = p.need(id)?;
                let all = p.files[&file].blocks.iter().enumerate();
                let mut new = String::new();
                for (k, b) in all {
                    if k == i {
                        new.push_str(text)
                    } else {
                        b.push_text(&mut new)
                    }
                    if !new.is_empty() && !new.ends_with('\n') {
                        new.push('\n');
                    }
                }
                return p.set_text(&file, &new);
            }
            let mut n = 0;
            let new = crate::text::pieces(text, || {
                n += 1;
                ThingId(n)
            })?;
            let own: Vec<&Block> =
                new.iter().filter(|x| x.is_thing() && (b.key.is_empty() || !x.key.is_empty())).collect();
            let blank = b.key.is_empty() || new[0].to_text().trim().is_empty();
            ensure!(
                own.len() == 1 && own[0].key == b.key && own[0].list == b.list && blank,
                "the text has to contain exactly one table, the same as before"
            );
            let mut all = String::new();
            new.iter().for_each(|b| b.push_text(&mut all));
            if !all.ends_with('\n') {
                all.push('\n');
            }
            p.change(id, |b| {
                b.renew(&all);
                Ok(())
            })
        })
    }
    /// Eine ganze Datei neu schreiben, Dinge darin behalten ihre Nummern. Auch für Gespräche und Skripte
    pub fn set_text(&mut self, file: &str, text: &str) -> Result<()> {
        self.edit(&format!("Edit {file}"), |p| {
            let mut new = super::file::Disk::read(file, text, || ThingId(u32::MAX))?.blocks;
            let now = p.files.get(file).with_context(|| format!("{file} is not open"))?.blocks.clone();
            if super::file::text(&now) == text {
                return Ok(());
            }
            p.number(&now, &mut new);
            p.touch(file);
            p.files.get_mut(file).unwrap().blocks = new;
            Ok(())
        })
    }
    /// Ein Stück ändern. Bleibt der Text gleich, geschieht nichts.
    pub(super) fn change(&mut self, id: ThingId, f: impl FnOnce(&mut Block) -> Result<()>) -> Result<()> {
        let (file, i) = self.need(id)?;
        let old = self.files[&file].blocks[i].clone();
        let mut new = (*old).clone();
        f(&mut new)?;
        if new.key.is_empty() && !new.to_text().is_empty() && !new.to_text().ends_with("\n\n") {
            let more = self.files[&file].blocks.len() > i + 1 && old.to_text().is_empty();
            if more {
                let t = new.to_text() + "\n";
                new.renew(&t);
            }
        }
        if !new.same(&old) {
            self.touch(&file);
            self.files.get_mut(&file).unwrap().blocks[i] = Arc::new(new);
        }
        Ok(())
    }
}
