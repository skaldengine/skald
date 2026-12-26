use crate::{Fault, Faults, Kind, read};
use toml::{
    Value,
    de::{DeTable, DeValue},
};
use toml_edit::{DocumentMut, InlineTable, Item, TableLike};

#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    Screen { key: String, value: Option<Value> },
    Set { block: String, key: String, value: Option<Value> },
    Add { block: String, kind: Kind, after: Option<String> },
    Remove { block: String },
    Rename { block: String, to: String },
    Copy { block: String, to: String },
    Preview { key: String, value: Option<Value> },
    Order { block: String, after: Option<String> },
}

#[derive(Clone)]
struct Piece {
    block: Option<String>,
    text: String,
}
struct Draft {
    pieces: Vec<Piece>,
}
type Done = Result<(), String>;

fn split(text: &str) -> Option<Draft> {
    let all = DeTable::parse(text).ok()?;
    let mut marks: Vec<(usize, Option<String>)> = vec![];
    for (k, v) in all.get_ref().iter() {
        match v.get_ref() {
            DeValue::Array(a) if k.get_ref() == "block" => {
                for b in a.iter() {
                    let name = b.get_ref().as_table().and_then(|t| t.get("name")?.get_ref().as_str());
                    marks.push((b.span().start, Some(name.unwrap_or_default().to_string())));
                }
            }
            DeValue::Table(_) => marks.push((v.span().start, None)),
            _ => {}
        }
    }
    marks.sort_by_key(|m| m.0);
    let mut pieces = vec![Piece { block: None, text: String::new() }];
    let mut from = 0;
    for (at, block) in marks {
        let at = above(text, at);
        pieces.last_mut()?.text = text.get(from..at)?.to_string();
        pieces.push(Piece { block, text: String::new() });
        from = at;
    }
    pieces.last_mut()?.text = text[from..].to_string();
    Some(Draft { pieces })
}
fn above(text: &str, at: usize) -> usize {
    let start = |at: usize| text[..at].rfind('\n').map_or(0, |i| i + 1);
    let mut top = start(at);
    while top > 0 {
        let line = start(top - 1);
        if !text[line..top].trim_start().starts_with('#') {
            break;
        }
        top = line;
    }
    top
}
fn put(table: &mut dyn TableLike, path: &[&str], value: Option<&toml_edit::Value>) -> Done {
    let [first, rest @ ..] = path else { return Ok(()) };
    if rest.is_empty() {
        let Some(v) = value else {
            table.remove(first);
            return Ok(());
        };
        if let Some(Item::Value(old)) = table.get_mut(first) {
            let decor = old.decor().clone();
            *old = v.clone();
            *old.decor_mut() = decor;
            return Ok(());
        }
        table.insert(first, Item::Value(v.clone()));
        return Ok(());
    }
    if table.get(first).is_none() {
        if value.is_none() {
            return Ok(());
        }
        table.insert(first, toml_edit::value(InlineTable::new()));
    }
    let inner = table.get_mut(first).and_then(Item::as_table_like_mut);
    put(inner.ok_or_else(|| format!("'{first}' is not a table"))?, rest, value)
}
fn written(v: Option<&Value>) -> Result<Option<toml_edit::Value>, String> {
    v.map(|v| v.to_string().parse::<toml_edit::Value>().map_err(|e| format!("{v} cannot be written: {e}"))).transpose()
}

impl Draft {
    fn find(&self, name: &str) -> Result<usize, String> {
        let at = self.pieces.iter().position(|p| p.block.as_deref() == Some(name));
        at.ok_or_else(|| format!("there is no block '{name}'"))
    }
    fn end(&self, at: usize) -> usize {
        let stem = format!("{}/", self.pieces[at].block.as_deref().unwrap_or_default());
        let below = |p: &Piece| p.block.as_ref().is_some_and(|b| b.starts_with(&stem));
        self.pieces.iter().rposition(below).map_or(at, |i| i.max(at)) + 1
    }
    fn head(&mut self, name: &str) -> usize {
        let marks = [format!("[{name}]"), format!("[{name}."), format!("[[{name}.")];
        let has = |p: &Piece| {
            p.block.is_none() && p.text.lines().any(|l| marks.iter().any(|m| l.trim_start().starts_with(m.as_str())))
        };
        if let Some(at) = self.pieces.iter().position(has) {
            return at;
        }
        let at = if name == "screen" { 1 } else { self.pieces.len() };
        self.insert(at, vec![Piece { block: None, text: format!("[{name}]\n") }]);
        at
    }
    fn edit(&mut self, at: usize, path: &str, value: Option<&toml_edit::Value>) -> Done {
        self.write(at, "screen", path, value)
    }
    fn write(&mut self, at: usize, head: &str, path: &str, value: Option<&toml_edit::Value>) -> Done {
        let piece = &mut self.pieces[at];
        let mut doc = piece.text.parse::<DocumentMut>().map_err(|e| format!("{e}"))?;
        let table = match piece.block {
            Some(_) => doc.get_mut("block").and_then(Item::as_array_of_tables_mut).and_then(|a| a.get_mut(0)),
            None => doc.get_mut(head).and_then(Item::as_table_mut),
        };
        put(table.ok_or("this table is not written with brackets")?, &path.split('.').collect::<Vec<_>>(), value)?;
        piece.text = doc.to_string();
        Ok(())
    }
    fn seam(&mut self, at: usize) {
        if at == 0 {
            return;
        }
        let last = at >= self.pieces.len();
        let text = &mut self.pieces[at - 1].text;
        if text.trim().is_empty() {
            return;
        }
        let end = text.trim_end_matches('\n').len();
        if last || !text.ends_with("\n\n") {
            text.truncate(end);
            text.push_str(if last { "\n" } else { "\n\n" });
        }
    }
    fn insert(&mut self, at: usize, new: Vec<Piece>) {
        let n = new.len();
        self.pieces.splice(at..at, new);
        (at..=at + n).for_each(|i| self.seam(i));
    }
    fn take(&mut self, name: &str) -> Result<Vec<Piece>, String> {
        let at = self.find(name)?;
        let stem = format!("{name}/");
        let own = |p: &Piece| p.block.as_ref().is_some_and(|b| b == name || b.starts_with(&stem));
        let (out, rest) = std::mem::take(&mut self.pieces).into_iter().partition(own);
        self.pieces = rest;
        self.seam(at.min(self.pieces.len()));
        Ok(out)
    }
    fn place(&self, name: &str, after: Option<&str>) -> Result<usize, String> {
        let own = up(name);
        match (after, own) {
            (Some(a), _) if up(a) != own => Err(format!("'{name}' and '{a}' do not stand in the same block")),
            (Some(a), _) => Ok(self.end(self.find(a)?)),
            (None, Some(up)) => Ok(self.find(up)? + 1),
            (None, None) => Ok(self.pieces.iter().position(|p| p.block.is_some()).unwrap_or(self.pieces.len())),
        }
    }
    fn act(&mut self, c: &Change) -> Done {
        match c {
            Change::Screen { key, value } => {
                let at = self.head("screen");
                self.edit(at, key, written(value.as_ref())?.as_ref())
            }
            Change::Preview { key, value } => {
                let at = self.head("preview");
                self.write(at, "preview", key, written(value.as_ref())?.as_ref())
            }
            Change::Set { block, key, value } => {
                if key == "name" {
                    return Err("a name is changed with rename".into());
                }
                let at = self.find(block)?;
                self.edit(at, key, written(value.as_ref())?.as_ref())
            }
            Change::Add { block, kind, after } => {
                self.free(block)?;
                let at = match (after, up(block)) {
                    (None, Some(up)) => self.end(self.find(up)?),
                    (after, _) => self.place(block, after.as_deref())?,
                };
                let mut text = format!("[[block]]\nname = {}\nkind = \"{kind}\"\n", Value::String(block.clone()));
                for need in kind.needs() {
                    let start = if *need == "value" { "0" } else { "\"new\"" };
                    text += &format!("{need} = {start}\n");
                }
                self.insert(at, vec![Piece { block: Some(block.clone()), text }]);
                Ok(())
            }
            Change::Remove { block } => self.take(block).map(drop),
            Change::Rename { block, to } => self.rename(block, to),
            Change::Copy { block, to } => self.copy(block, to),
            Change::Order { block, after } => {
                let moved = self.take(block)?;
                let at = self.place(block, after.as_deref())?;
                self.insert(at, moved);
                Ok(())
            }
        }
    }
    fn own(&self, name: &str) -> Vec<usize> {
        let of = |p: &Piece| p.block.as_deref()?.strip_prefix(name).map(|r| r.is_empty() || r.starts_with('/'));
        (0..self.pieces.len()).filter(|i| of(&self.pieces[*i]) == Some(true)).collect()
    }
    fn call(&mut self, some: impl IntoIterator<Item = usize>, from: &str, to: &str) -> Done {
        for i in some {
            let old = self.pieces[i].block.clone().unwrap_or_default();
            let new = format!("{to}{}", &old[from.len()..]);
            self.edit(i, "name", Some(&toml_edit::Value::from(new.as_str())))?;
            self.pieces[i].block = Some(new);
        }
        Ok(())
    }
    fn free(&self, name: &str) -> Done {
        if self.find(name).is_ok() { Err(format!("there is already a block '{name}'")) } else { Ok(()) }
    }
    fn rename(&mut self, from: &str, to: &str) -> Done {
        self.free(to)?;
        self.find(from)?;
        if to.strip_prefix(from).is_some_and(|rest| rest.starts_with('/')) {
            return Err(format!("'{from}' cannot stand in itself"));
        }
        self.call(self.own(from), from, to)?;
        if up(from) != up(to) {
            let moved = self.take(to)?;
            let at = match up(to) {
                Some(up) => self.end(self.find(up)?),
                None => self.place(to, None)?,
            };
            self.insert(at, moved);
        }
        Ok(())
    }
    fn copy(&mut self, from: &str, to: &str) -> Done {
        self.free(to)?;
        let first = self.find(from)?;
        let new: Vec<Piece> = self.own(from).into_iter().map(|i| self.pieces[i].clone()).collect();
        let at = match up(to) {
            same if same == up(from) => self.end(first),
            Some(up) => self.end(self.find(up)?),
            None => self.place(to, None)?,
        };
        let n = new.len();
        self.insert(at, new);
        self.call(at..at + n, from, to)
    }
}
fn up(name: &str) -> Option<&str> {
    name.rsplit_once('/').map(|n| n.0)
}
pub fn change(file: &str, text: &str, all: &[Change]) -> Result<String, Faults> {
    let windows = text.contains("\r\n");
    let plain = text.replace("\r\n", "\n");
    let before = read(file, &plain).map_or_else(|f| f.0.len(), |_| 0);
    let fault = |text: String| Faults(vec![Fault { file: file.into(), line: 1, text }]);
    let Some(mut draft) = split(&plain) else { return read(file, &plain).map(|_| plain) };
    for c in all {
        draft.act(c).map_err(fault)?;
    }
    let out: String = draft.pieces.iter().map(|p| p.text.as_str()).collect();
    match read(file, &out) {
        Err(f) if f.0.len() > before => Err(f),
        _ => Ok(if windows { out.replace('\n', "\r\n") } else { out }),
    }
}
