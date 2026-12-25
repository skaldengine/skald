//! Einen Wert in einem gelesenen Text setzen, ohne die Umgebung anzufassen: Kommentare und Form bleiben.
use super::{format, list};
use anyhow::{Context, Result, anyhow, bail, ensure};
use serde_json::Value;
use toml_edit::{InlineTable, Item as Node, TableLike};

/// Einen Schritt tiefer, notfalls in eine neue Tabelle
pub fn step<'n>(at: &'n mut Node, p: &str) -> Result<&'n mut Node> {
    if let Ok(i) = p.parse::<usize>()
        && !at.is_table_like()
    {
        return at.get_mut(i).with_context(|| format!("there is no item number {i}"));
    }
    make_room(at, p);
    let t = at.as_table_like_mut().context("not a table")?;
    if t.get(p).is_none() {
        t.insert(p, toml_edit::value(toml_edit::InlineTable::new()));
    }
    Ok(t.get_mut(p).unwrap())
}
pub fn put(at: &mut Node, last: &str, v: Option<&Value>) -> Result<()> {
    if let Some(a) = at.as_array_mut() {
        let i: usize = last.parse().map_err(|_| anyhow!("a list needs a number"))?;
        ensure!(i < a.len() || (i == a.len() && v.is_some()), "the list has {} items", a.len());
        match v {
            None => list::remove(a, i),
            Some(v) if i == a.len() => list::insert(a, i, parsed(v)?),
            Some(v) => drop(a.replace(i, parsed(v)?)),
        }
        return Ok(());
    }
    if let Some(a) = at.as_array_of_tables_mut() {
        let i: usize = last.parse().map_err(|_| anyhow!("a list needs a number"))?;
        ensure!(i < a.len(), "the list has {} items", a.len());
        ensure!(v.is_none(), "written as [[tables]] in the file, change its keys one by one");
        a.remove(i);
        return Ok(());
    }
    if v.is_some() {
        make_room(at, last);
    }
    let Some(t) = at.as_table_like_mut() else { bail!("not a table") };
    let Some(v) = v else {
        t.remove(last);
        if let Some(t) = at.as_inline_table_mut().filter(|t| is_airy(t)) {
            end_space(t, "", " ");
        }
        return Ok(());
    };
    replace(t, last, v)
}
/// Der Kommentar hinter dem alten Wert bleibt stehen
fn replace(t: &mut dyn TableLike, k: &str, v: &Value) -> Result<()> {
    let mut new = parsed(v)?;
    match t.get_mut(k) {
        Some(Node::Value(old)) => {
            // Wer eine Karte in ''' schrieb, bekommt sie so zurück
            let quoted = old.as_str().is_some() && old.to_string().trim_start().starts_with("'''");
            if let Some(t) = v.as_str().filter(|_| quoted).and_then(format::plain) {
                new = t.parse().map_err(|e: toml_edit::TomlError| anyhow!("{e}"))?;
            }
            *new.decor_mut() = old.decor().clone();
            *old = new;
        }
        Some(n) if n.is_table() || n.is_array_of_tables() => {
            // Eine eigene `[tabelle]` bleibt eine: Schlüssel für Schlüssel
            let (Some(o), Some(t)) = (v.as_object(), n.as_table_mut()) else {
                bail!("written as a [table] in the file, it cannot become a plain value")
            };
            // `null` gibt es in TOML nicht: Der Schlüssel fehlt
            t.retain(|k, _| o.get(k).is_some_and(|v| !v.is_null()));
            for (k, v) in o.iter().filter(|v| !v.1.is_null()) {
                replace(t, k, v)?;
            }
        }
        _ => drop(t.insert(k, Node::Value(new))),
    }
    Ok(())
}
fn make_room(at: &mut Node, new: &str) {
    if let Some(t) = at.as_inline_table_mut().filter(|t| !t.contains_key(new)) {
        end_space(t, " ", "");
    }
}
fn is_airy(t: &InlineTable) -> bool {
    let first = t.iter().next().and_then(|(k, _)| t.key(k)?.leaf_decor().prefix()?.as_str());
    first == Some(" ")
}
fn end_space(t: &mut InlineTable, from: &str, to: &str) {
    if let Some((_, value)) = t.iter_mut().last()
        && value.decor().suffix().and_then(|s| s.as_str()).unwrap_or_default() == from
    {
        value.decor_mut().set_suffix(to);
    }
}
pub fn parsed(v: &Value) -> Result<toml_edit::Value> {
    format::write_value(v).parse().map_err(|e: toml_edit::TomlError| anyhow!("{e}"))
}
