//! Ein Stück einer Datei: der Text eines Dings mit seinen Kommentaren. Gelesen wird er nur, wenn jemand Werte will.
use super::{Path, Rows, format, list, scan::value_end};
use crate::{ThingId, schema};
use anyhow::{Context, Result, anyhow, bail, ensure};
use serde_json::Value;
use std::sync::{Arc, OnceLock};
use toml_edit::{DocumentMut, Item as Node, TableLike};

#[derive(Clone, Debug)]
pub struct Block {
    pub id: ThingId,
    /// Name der Tabelle, leer: Wurzel der Datei oder nur Kommentare
    pub key: String,
    /// `[[…]]`
    pub list: bool,
    /// Ohne die Zeilen von `rows`
    text: Arc<str>,
    /// Zeilen und wo in `text` sie stehen
    rows: Option<(usize, Rows)>,
    values: OnceLock<Value>,
    /// Kein TOML, siehe [`super::sections`]
    plain: bool,
}
impl Block {
    /// Kommentare, die zu keinem Ding gehören
    pub const NONE: ThingId = ThingId(0);

    pub fn new(id: ThingId, key: &str, list: bool, text: &str) -> Self {
        let cut = (list && key == "place").then(|| rows_in(text)).flatten();
        let (text, rows) = match cut {
            Some((a, b)) => (format!("{}{}", &text[..a], &text[b..]).into(), Some((a, Rows::new(&text[a..b])))),
            None => (text.into(), None),
        };
        Self { id, key: key.into(), list, text, rows, values: OnceLock::new(), plain: false }
    }
    pub fn plain(id: ThingId, key: &str, text: &str) -> Self {
        let values = Value::Null.into();
        Self { id, key: key.into(), list: false, text: text.into(), rows: None, values, plain: true }
    }
    pub fn is_plain(&self) -> bool {
        self.plain
    }
    pub fn is_thing(&self) -> bool {
        self.id != Self::NONE
    }
    pub fn with_id(&self, id: ThingId) -> Self {
        Self { id, ..self.clone() }
    }
    pub fn push_text(&self, out: &mut String) {
        match &self.rows {
            None => out.push_str(&self.text),
            Some((at, r)) => {
                out.push_str(&self.text[..*at]);
                r.push_text(out);
                out.push_str(&self.text[*at..]);
            }
        }
    }
    pub fn to_text(&self) -> String {
        let mut t = String::with_capacity(self.text.len());
        self.push_text(&mut t);
        t
    }
    /// Gleicher Text? Zeilen dürfen andere Nummern haben
    pub fn same(&self, b: &Self) -> bool {
        self.text == b.text && self.rows.is_some() == b.rows.is_some() && self.to_text() == b.to_text()
    }
    pub fn lines(&self) -> usize {
        self.text.matches('\n').count() + self.rows.as_ref().map_or(0, |r| r.1.count())
    }
    /// Zeilen über der, in der `[…]` steht
    pub fn above(&self) -> usize {
        let sign = if self.plain { "==" } else { "[" };
        self.text.lines().take_while(|l| !l.trim_start().starts_with(sign)).count()
    }
    /// Zeilen über der ersten Zeile von `rows`
    pub fn above_rows(&self) -> usize {
        self.rows.as_ref().map_or(0, |(at, _)| self.text[..*at].matches('\n').count())
    }
    pub fn rows(&self) -> Option<&Rows> {
        self.rows.as_ref().map(|r| &r.1)
    }
    pub fn set_rows(&mut self, r: Rows) {
        if let Some(old) = &mut self.rows {
            old.1 = r;
        }
    }
    /// Alle Werte, wie sie im Text stehen, ohne `rows`
    pub fn values(&self) -> &Value {
        self.values.get_or_init(|| {
            let all: Value = toml::from_str(&self.text).unwrap_or_default();
            let mut v = match (&all, self.key.is_empty()) {
                (_, true) => all,
                (_, false) if self.list => all[&self.key][0].clone(),
                _ => all[&self.key].clone(),
            };
            if self.rows.is_some() {
                v.as_object_mut().map(|o| o.remove("rows"));
            }
            v
        })
    }
    /// Einen Wert schreiben oder mit `None` entfernen. Fehlende Tabellen auf dem Weg entstehen.
    pub fn set(&mut self, path: &Path, v: Option<&Value>) -> Result<()> {
        ensure!(!self.plain, "this is text without keys");
        ensure!(path.first() != "rows" || self.rows.is_none(), "rows are edited one by one, or with set_rows");
        let mut doc: DocumentMut = self.text.parse().map_err(|e| anyhow!("{e}"))?;
        let (way, last) = path.split();
        let mut at = self.table(&mut doc)?;
        for (i, p) in way.iter().enumerate() {
            let here = || way[..=i].join(".");
            if v.is_none() && at.as_table_like().is_some_and(|t| t.get(p).is_none()) {
                return Ok(());
            }
            at = step(at, p).with_context(|| format!("'{}' has no value of its own to change", here()))?;
        }
        put(at, last, v).with_context(|| format!("'{}'", path.parts().join(".")))?;
        self.renew(&doc.to_string());
        Ok(())
    }
    /// Einen Eintrag in eine Liste einfügen, `nr` ist danach seine Nummer. Fehlt die Liste, entsteht sie
    pub fn insert(&mut self, path: &Path, nr: usize, v: &Value) -> Result<()> {
        let mut doc: DocumentMut = self.text.parse().map_err(|e| anyhow!("{e}"))?;
        let mut at = self.table(&mut doc)?;
        let (way, last) = path.split();
        for p in way {
            at = step(at, p)?;
        }
        let t = at.as_table_like_mut().context("not a table")?;
        if t.get(last).is_none() {
            t.insert(last, toml_edit::value(toml_edit::Array::new()));
        }
        let a = t.get_mut(last).and_then(|n| n.as_array_mut()).context("written as [[tables]], edit it as text")?;
        ensure!(nr <= a.len(), "the list has {} items", a.len());
        list::insert(a, nr, parsed(v)?);
        self.renew(&doc.to_string());
        Ok(())
    }
    /// Ganzen Text ersetzen. Die Zeilen behalten ihre Nummern.
    pub fn renew(&mut self, text: &str) {
        if self.plain {
            self.text = text.into();
            return;
        }
        let old = self.rows.take();
        let new = Self::new(self.id, &self.key, self.list, text);
        *self = new;
        if let (Some(r), Some((_, old))) = (&mut self.rows, old) {
            // `text` kam ohne Zeilen? Dann gelten die alten
            if r.1.count() == 0 { r.1 = old } else { r.1.adopt(&old) }
        }
    }
    /// Schlüssel in gewohnter Reihenfolge, eine Leerzeile dahinter, außer am Ende der Datei. Mit Kommentaren dazwischen bleibt sie, wie sie ist.
    pub fn tidy(&mut self, last: bool) -> Result<()> {
        let mut doc: DocumentMut = self.text.parse().map_err(|e| anyhow!("{e}"))?;
        let above: String = self.text.lines().take(self.above()).map(|l| format!("{l}\n")).collect();
        if !self.text[above.len().min(self.text.len())..].contains('#')
            && let Some(t) = self.table(&mut doc)?.as_table_mut()
        {
            t.sort_values_by(|a, _, b, _| schema::order(a).cmp(&schema::order(b)));
        }
        let t = doc.to_string();
        let t = t.trim_matches('\n');
        self.renew(&if t.is_empty() { String::new() } else { format!("{t}{}", if last { "\n" } else { "\n\n" }) });
        Ok(())
    }
    pub fn adopt_rows(&mut self, old: &Block) {
        if let (Some(r), Some((_, old))) = (&mut self.rows, &old.rows) {
            r.1.adopt(old);
        }
    }
    fn table<'d>(&self, doc: &'d mut DocumentMut) -> Result<&'d mut Node> {
        if self.key.is_empty() {
            return Ok(doc.as_item_mut());
        }
        let n = doc.get_mut(&self.key).context("the table is gone")?;
        if self.list { n.get_mut(0).context("the table is gone") } else { Ok(n) }
    }
}
/// Einen Schritt tiefer, notfalls in eine neue Tabelle
fn step<'n>(at: &'n mut Node, p: &str) -> Result<&'n mut Node> {
    if let Ok(i) = p.parse::<usize>()
        && !at.is_table_like()
    {
        return at.get_mut(i).with_context(|| format!("there is no item number {i}"));
    }
    let t = at.as_table_like_mut().context("not a table")?;
    if t.get(p).is_none() {
        t.insert(p, toml_edit::value(toml_edit::InlineTable::new()));
    }
    Ok(t.get_mut(p).unwrap())
}
fn put(at: &mut Node, last: &str, v: Option<&Value>) -> Result<()> {
    if let Some(a) = at.as_array_mut() {
        let i: usize = last.parse().map_err(|_| anyhow!("a list needs a number"))?;
        ensure!(i < a.len() || (i == a.len() && v.is_some()), "the list has {} items", a.len());
        match v {
            None => drop(a.remove(i)),
            Some(v) if i == a.len() => list::insert(a, i, parsed(v)?),
            Some(v) => drop(a.replace(i, parsed(v)?)),
        }
        return Ok(());
    }
    let Some(t) = at.as_table_like_mut() else { bail!("not a table") };
    let Some(v) = v else {
        t.remove(last);
        return Ok(());
    };
    replace(t, last, v)
}
/// Der Kommentar hinter dem alten Wert bleibt stehen
fn replace(t: &mut dyn TableLike, k: &str, v: &Value) -> Result<()> {
    let mut new = parsed(v)?;
    match t.get_mut(k) {
        Some(Node::Value(old)) => {
            *new.decor_mut() = old.decor().clone();
            *old = new;
        }
        Some(n) if n.is_table() || n.is_array_of_tables() => {
            // Eine eigene `[tabelle]` bleibt eine: Schlüssel für Schlüssel
            let (Some(o), Some(t)) = (v.as_object(), n.as_table_mut()) else {
                bail!("written as a [table] in the file, it cannot become a plain value")
            };
            t.retain(|k, _| o.contains_key(k));
            for (k, v) in o {
                replace(t, k, v)?;
            }
        }
        _ => drop(t.insert(k, Node::Value(new))),
    }
    Ok(())
}
fn parsed(v: &Value) -> Result<toml_edit::Value> {
    format::write_value(v).parse().map_err(|e: toml_edit::TomlError| anyhow!("{e}"))
}
/// Anfang und Ende der Zeilen in `rows = """…"""`
fn rows_in(text: &str) -> Option<(usize, usize)> {
    let mut at = 0;
    while at < text.len() {
        let l = &text[at..];
        let end = value_end(l);
        let key = l.trim_start().strip_prefix("rows").map(str::trim_start);
        if let Some(v) = key.and_then(|k| k.strip_prefix('=')).map(str::trim_start) {
            let quote = ["\"\"\"\n", "'''\n"].into_iter().find(|q| v.starts_with(q))?;
            let a = at + (l.len() - v.len()) + quote.len();
            let b = a + text[a..].find(&quote[..3])?;
            // Nur wenn die Anführungszeichen am Ende in einer eigenen Zeile stehen
            return (a == b || text[..b].ends_with('\n')).then_some((a, b));
        }
        at += end;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn after(text: &str, key: &str, path: &str, v: Option<Value>) -> String {
        let mut b = Block::new(ThingId(1), key, text.contains("[["), text);
        b.set(&Path::parse(path).unwrap(), v.as_ref()).unwrap();
        b.to_text()
    }
    #[test]
    fn only_the_value_changes() {
        let t = "# Held\n[[entity]]\nname = \"held\"   # wichtig\npos = [0, 1, 2] # hier\nlight = { power = 3, range=4 }\n\n";
        let to = |a: &str, b: &str| t.replace(a, b);
        assert_eq!(after(t, "entity", "pos", Some(json!([1.5, 0, 2]))), to("[0, 1, 2]", "[1.5, 0, 2]"));
        assert_eq!(after(t, "entity", "pos.1", Some(json!(7))), to("[0, 1, 2]", "[0, 7, 2]"));
        assert_eq!(after(t, "entity", "light.power", Some(json!(9.5))), to("power = 3", "power = 9.5"));
        assert_eq!(after(t, "entity", "glow", Some(json!(2))), to("4 }\n", "4 }\nglow = 2\n"));
        assert_eq!(after(t, "entity", "pos", None), to("pos = [0, 1, 2] # hier\n", ""));
        assert_eq!(after(t, "entity", "fire.power", Some(json!(2))), to("4 }\n", "4 }\nfire = { power = 2 }\n"));
    }
    #[test]
    fn tables_of_their_own_stay_tables() {
        let t = "[gold]\nblend = 8.0\n[gold.a]\nset = \"gold\"\n";
        assert_eq!(after(t, "gold", "a.size", Some(json!(0.5))), format!("{t}size = 0.5\n"));
        assert_eq!(after("", "", "title", Some(json!("x"))), "title = \"x\"\n");
    }
    #[test]
    fn rows_stay_out_of_the_way() {
        let t = "[[place]]\nmodel = \"a\"\nrows = \"\"\"\n1 2 3 # eins\n\n4 5 6\n\"\"\"\ntags = [\"b\"]\n";
        let mut b = Block::new(ThingId(1), "place", true, t);
        assert_eq!((b.to_text(), b.lines(), b.above_rows()), (t.into(), 8, 3));
        b.set(&Path::parse("model").unwrap(), Some(&json!("c"))).unwrap();
        assert_eq!(b.to_text(), t.replace("\"a\"", "\"c\""));
        let r = b.rows().unwrap();
        let ids: Vec<_> = r.rows().map(|l| l.id.0).collect();
        assert_eq!(ids, [1, 2]);
        assert_eq!(b.values(), &json!({"model": "c", "tags": ["b"]}));
    }
}
