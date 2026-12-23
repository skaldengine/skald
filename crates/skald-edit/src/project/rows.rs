//! Einzelne Zeilen eines `[[place]]`: Werte lesen und schreiben, Zeilen anfügen und entfernen.
use super::{Project, query::text};
use crate::{
    Item, RowId, ThingId, Value, json,
    text::{Block, Rows, write_value},
};
use anyhow::{Context, Result, bail, ensure};
use skald_core::scene::{COLUMNS, Column, FLAT_COLUMNS};
use std::collections::BTreeSet;

pub fn columns(b: &Block) -> Vec<Column> {
    let t = text(b, "columns");
    // Zwei Werte in einer Zeile gibt es nur in der Ebene
    let two = || b.rows().is_some_and(|r| r.rows().any(|l| l.words().count() == 2));
    let has = |k: &str| b.values().get(k).is_some();
    let flat = has("sprite") || has("body") || t.is_empty() && b.key == "prefab" && two();
    let own = if flat { FLAT_COLUMNS } else { COLUMNS };
    let ground = b.values().get("ground").and_then(|v| v.as_bool()).unwrap_or_default();
    Column::list(if t.is_empty() { own } else { t }, flat, ground).unwrap_or_default()
}
/// Spalten, die zusammen einen Wert ergeben
fn parts(path: &str) -> Option<&'static [Column]> {
    Some(match path {
        "pos" => &[Column::X, Column::Y, Column::Z],
        "rot" => &[Column::Yaw, Column::Pitch, Column::Roll],
        _ => return None,
    })
}
fn number(w: &str) -> Option<Value> {
    w.parse::<i64>().map(|i| json!(i)).ok().or_else(|| w.parse::<f64>().ok().map(|f| json!(f)))
}
pub fn get(b: &Block, r: RowId, path: &str) -> Option<Value> {
    let (all, line) = (columns(b), b.rows()?.get(r)?);
    let words: Vec<&str> = line.words().collect();
    let word = |c: Column| words.get(all.iter().position(|x| *x == c)?).copied();
    let base = |i: usize| b.values().get(path).and_then(|v| v.get(i)).cloned().unwrap_or(json!(0));
    if let Some((p, i)) = path.split_once('.').and_then(|(p, i)| Some((p, i.parse::<usize>().ok()?))) {
        return get(b, r, p)?.get(i).cloned();
    }
    if let Some(p) = parts(path) {
        if p.iter().all(|c| word(*c).is_none()) {
            return None;
        }
        return Some(p.iter().enumerate().map(|(i, c)| word(*c).and_then(number).unwrap_or_else(|| base(i))).collect());
    }
    if path == "scale" && word(Column::Scale).is_none() {
        let each = [Column::ScaleX, Column::ScaleY, Column::ScaleZ].map(|c| word(c).and_then(number));
        return each.iter().any(|c| c.is_some()).then(|| each.into_iter().map(|c| c.unwrap_or(json!(1))).collect());
    }
    let c = Column::ALL.iter().find(|c| c.0 == path)?.1;
    word(c).and_then(|w| if c == Column::Model { Some(json!(w)) } else { number(w) })
}

impl Project {
    pub(super) fn set_row(&mut self, id: ThingId, r: RowId, path: &str, v: &Value) -> Result<()> {
        let b = self.block(id).context("the thing does not exist any more")?;
        let all = columns(b);
        let mut set: Vec<(Column, String)> = vec![];
        if let Some((p, i)) = path.split_once('.').and_then(|(p, i)| Some((p, i.parse::<usize>().ok()?))) {
            let mut whole = self.value(Item::row(id, r), p).with_context(|| format!("'{p}' does not exist"))?;
            *whole.get_mut(i).with_context(|| format!("'{p}' has no number {i}"))? = v.clone();
            return self.set_row(id, r, p, &whole);
        }
        // Hat die Größe drei Spalten, gilt eine einzelne Zahl für alle drei
        let three = (path == "scale" && v.is_number() && all.contains(&Column::ScaleX)).then(|| json!([v, v, v]));
        let v = three.as_ref().unwrap_or(v);
        if let Some(p) = parts(path) {
            // In der Ebene gibt es keine Spalte für z, und eine 0 braucht dort auch keine
            let flat = !all.contains(&Column::Z);
            let v = v.as_array().filter(|v| v.len() == 3 || flat && v.len() == 2);
            let v = v.with_context(|| format!("{path} needs three numbers"))?;
            let kept = p.iter().zip(v).filter(|(c, v)| !flat || all.contains(c) || v.as_f64() != Some(0.0));
            set.extend(kept.map(|(c, v)| (*c, write_value(v))));
        } else if let (true, Some(v)) = (path == "scale", v.as_array()) {
            ensure!(v.len() == 3, "scale needs one or three numbers");
            let each = [Column::ScaleX, Column::ScaleY, Column::ScaleZ];
            if v.iter().all(|x| crate::schema::equal(x, &v[0])) && !all.contains(&Column::ScaleX) {
                set.push((Column::Scale, write_value(&v[0])));
            } else {
                set.extend(each.iter().zip(v).map(|(c, v)| (*c, write_value(v))));
            }
        } else {
            let c = Column::ALL.iter().find(|c| c.0 == path).map(|c| c.1);
            let c =
                c.with_context(|| format!("a row has no '{path}'. Take it out of the [[place]] with detach first"))?;
            set.push((c, v.as_str().map_or_else(|| write_value(v), String::from)));
        }
        // Was schon in der Tabelle gilt, braucht keine Spalte
        let missing: Vec<Column> = set.iter().map(|s| s.0).filter(|c| !all.contains(c)).collect();
        if !missing.is_empty() {
            let same = self.value(Item::row(id, r), path).is_some_and(|old| crate::schema::equal(&old, v));
            if same {
                return Ok(());
            }
            self.add_columns(id, &missing)?;
        }
        self.change_row(id, r, |all, words| {
            for (c, w) in &set {
                let k = all.iter().position(|x| x == c).unwrap();
                words[k].clone_from(w);
            }
        })
    }
    pub(super) fn unset_row(&mut self, id: ThingId, r: RowId, path: &str) -> Result<()> {
        ensure!(!["pos", "x", "y", "z", "model"].contains(&path), "a row always needs its {path}");
        let base = self.value(id, path).unwrap_or_else(|| if path == "variation" { json!(0.5) } else { json!(0) });
        if self.get(Item::row(id, r), path).is_none() { Ok(()) } else { self.set_row(id, r, path, &base) }
    }
    /// Neue Spalten hinten anfügen, alle Zeilen bekommen den Wert, der für sie bisher galt
    fn add_columns(&mut self, id: ThingId, new: &[Column]) -> Result<()> {
        let b = self.block(id).context("the thing does not exist any more")?;
        let mut all = columns(b);
        // Statt `scale` drei einzelne: die alte Spalte weicht
        ensure!(
            !new.contains(&Column::Model),
            "this [[place]] has one model for all rows. Change its model, or detach"
        );
        let one = new.contains(&Column::ScaleX).then(|| all.iter().position(|c| *c == Column::Scale)).flatten();
        let fills: Vec<String> = (all.iter().chain(new)).map(|c| base(b, *c)).collect();
        let n = all.len();
        all.extend(new);
        all.remove_at(one);
        let names: Vec<&str> = all.iter().map(|c| c.name()).collect();
        let widen = |words: &mut Vec<String>| {
            words.extend((words.len()..n).map(|i| fills[i].clone()));
            let old = one.map(|i| words[i].clone());
            words.extend(new.iter().zip(&fills[n..]).map(|(c, f)| match (c, &old) {
                (Column::ScaleX | Column::ScaleY | Column::ScaleZ, Some(o)) => o.clone(),
                _ => f.clone(),
            }));
            words.remove_at(one);
        };
        let mut rows = b.rows().cloned().unwrap_or_default();
        rows.edit(
            |l| {
                let mut words: Vec<String> = l.words().map(String::from).collect();
                widen(&mut words);
                Some(l.with(&words))
            },
            |l| l.is_row(),
        );
        self.change(id, |b| {
            b.set_rows(rows);
            b.set(&crate::text::Path::parse("columns")?, Some(&json!(names.join(" "))))
        })
    }
    fn change_row(&mut self, id: ThingId, r: RowId, f: impl FnOnce(&[Column], &mut Vec<String>)) -> Result<()> {
        let b = self.block(id).context("the thing does not exist any more")?;
        let all = columns(b);
        let mut rows = b.rows().cloned().context("this [[place]] has no rows")?;
        let line = rows.get(r).context("the row does not exist any more")?;
        let mut words: Vec<String> = line.words().map(String::from).collect();
        let (had, fills) = (words.len(), all.iter().map(|c| base(b, *c)).collect::<Vec<_>>());
        words.extend(fills[had.min(fills.len())..].iter().cloned());
        f(&all, &mut words);
        // Was hinten nur die Vorgabe wiederholt, war vorher auch nicht da
        while words.len() > had && fills.get(words.len() - 1) == words.last() {
            words.pop();
        }
        // Auch der Abstand zwischen den Zahlen bleibt, wenn sich nichts ändert
        if line.words().eq(words.iter()) {
            return Ok(());
        }
        let line = line.with(&words);
        rows.replace(line);
        self.change(id, |b| {
            b.set_rows(rows);
            Ok(())
        })
    }
    /// Zeilen anfügen, eine Liste von Werten je Zeile in der Reihenfolge der Spalten. `after`: hinter dieser Zeile,
    /// sonst am Ende. Rückgabe: ihre Nummern
    pub fn add_rows(&mut self, id: ThingId, after: Option<RowId>, rows: &[Vec<Value>]) -> Result<Vec<RowId>> {
        let word = |v: &Value| v.as_str().map_or_else(|| write_value(v), String::from);
        let lines: Vec<String> = rows.iter().map(|r| r.iter().map(word).collect::<Vec<_>>().join(" ")).collect();
        self.edit(&format!("Place {} things", rows.len()), |p| p.add_lines(id, after, &lines))
    }
    pub(super) fn add_lines(&mut self, id: ThingId, after: Option<RowId>, lines: &[String]) -> Result<Vec<RowId>> {
        self.ensure_rows(id)?;
        let b = self.block(id).context("the thing does not exist any more")?;
        let mut all: Rows = b.rows().cloned().context("rows has to be written as a text of several lines: \"\"\"")?;
        let n = columns(b).len();
        for l in lines {
            let have = l.split_whitespace().count();
            ensure!(have >= 3 && have <= n, "a row of this [[place]] has 3 to {n} values, not {have}: '{l}'");
        }
        let new: Vec<_> = lines.iter().map(|l| all.line(l)).collect();
        let ids = new.iter().map(|l| l.id).collect();
        all.insert(after, new);
        self.change(id, |b| {
            b.set_rows(all);
            Ok(())
        })?;
        Ok(ids)
    }
    /// Einem `[[place]]` ohne Zeilen eine leere Liste geben
    fn ensure_rows(&mut self, id: ThingId) -> Result<()> {
        let b = self.block(id).context("the thing does not exist any more")?;
        if b.rows().is_some() {
            return Ok(());
        }
        ensure!(b.key == "place" && b.list, "only a [[place]] has rows");
        ensure!(b.values().get("rows").is_none(), "rows has to be written as a text of several lines: \"\"\"");
        let t = b.to_text();
        let end = t.trim_end().len();
        let t = format!("{}\nrows = \"\"\"\n\"\"\"\n{}", &t[..end], t[end..].strip_prefix('\n').unwrap_or_default());
        self.change(id, |b| {
            b.renew(&t);
            Ok(())
        })
    }
    pub(super) fn delete_rows(&mut self, id: ThingId, gone: &BTreeSet<RowId>) -> Result<()> {
        let b = self.block(id).context("the thing does not exist any more")?;
        let Some(mut rows) = b.rows().cloned() else { bail!("only a [[place]] has rows") };
        rows.edit(|_| None, |l| gone.contains(&l.id));
        self.change(id, |b| {
            b.set_rows(rows);
            Ok(())
        })
    }
}
/// Wert, den eine kürzere Zeile in dieser Spalte hat
fn base(b: &Block, c: Column) -> String {
    let v = b.values();
    let of = |k: &str, i: usize| v.get(k).and_then(|v| v.get(i)).map(write_value);
    let scale = |i: usize| of("scale", i).or_else(|| v.get("scale").filter(|s| s.is_number()).map(write_value));
    match c {
        // Steht immer da, wo es die Spalte gibt
        Column::Model => String::new(),
        Column::X | Column::Y | Column::Z => "0".into(),
        Column::Yaw => of("rot", 0).unwrap_or("0".into()),
        Column::Pitch => of("rot", 1).unwrap_or("0".into()),
        Column::Roll => of("rot", 2).unwrap_or("0".into()),
        Column::Scale | Column::ScaleX => scale(0).unwrap_or("1".into()),
        Column::ScaleY => scale(1).unwrap_or("1".into()),
        Column::ScaleZ => scale(2).unwrap_or("1".into()),
        Column::Variation => "0.5".into(),
        Column::Snow => v.get("snow").map_or("-1".into(), write_value),
        Column::Glow => v.get("glow").map_or("0".into(), write_value),
    }
}
trait RemoveAt {
    fn remove_at(&mut self, i: Option<usize>);
}
impl<T> RemoveAt for Vec<T> {
    fn remove_at(&mut self, i: Option<usize>) {
        if let Some(i) = i {
            self.remove(i);
        }
    }
}
