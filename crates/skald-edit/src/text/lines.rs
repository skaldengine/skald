use super::{
    Path,
    format::{key, write_value},
    put::{put, step},
    scan::{Row, line},
};
use crate::schema;
use anyhow::{Context, Result, anyhow};
use serde_json::{Map, Value};
use std::ops::Range;
use toml_edit::{DocumentMut, Item as Node, TomlError};

#[derive(Clone, Copy, Default)]
pub struct Style<'a> {
    pub dotted: bool,
    pub fields: &'a [String],
}
struct Statement {
    path: Vec<String>,
    section: usize,
    name: Range<usize>,
    whole: Range<usize>,
}
struct Section {
    path: Vec<String>,
    list: bool,
    start: usize,
    body: usize,
    name: Range<usize>,
}
struct Sheet {
    sections: Vec<Section>,
    all: Vec<Statement>,
}
impl Sheet {
    fn read(text: &str) -> Result<Self> {
        let mut sheet = Self { sections: vec![], all: vec![] };
        let mut at = 0;
        while at < text.len() {
            let (row, end) = line(text, at);
            match row {
                Row::Header { path, list } => {
                    let start = at + text[at..end].find(path).context("a header without a name")?;
                    let name = start..start + path.len();
                    let path = Path::parse(path)?.parts()[1..].to_vec();
                    sheet.sections.push(Section { path, list, start: at, body: end, name });
                }
                Row::Value => {
                    let section = sheet.sections.len().checked_sub(1).context("a value above the table")?;
                    let raw = &text[at..end];
                    let word = &raw[..equals(raw).context("a line without =")?];
                    let start = at + word.len() - word.trim_start().len();
                    let name = start..start + word.trim().len();
                    let own = Path::parse(word)?;
                    let path = [sheet.sections[section].path.as_slice(), own.parts()].concat();
                    sheet.all.push(Statement { path, section, name, whole: at..end });
                }
                Row::Blank | Row::Comment => {}
            }
            at = end;
        }
        Ok(sheet)
    }
    fn end_of(&self, section: usize) -> usize {
        let last = self.all.iter().rev().find(|s| s.section == section);
        last.map_or(self.sections[section].body, |s| s.whole.end)
    }
    fn below(&self, way: &[String]) -> Vec<Range<usize>> {
        let sections = self.sections.iter().enumerate().filter(|(_, s)| !s.path.is_empty() && s.path.starts_with(way));
        let mut out: Vec<Range<usize>> = sections.map(|(i, s)| s.start..self.end_of(i)).collect();
        let own = self.all.iter().filter(|s| s.path.starts_with(way)).map(|s| s.whole.clone());
        let own: Vec<_> = own.filter(|r| !out.iter().any(|o| o.start <= r.start && r.end <= o.end)).collect();
        out.extend(own);
        out.sort_by_key(|r| r.start);
        out
    }
}
fn equals(line: &str) -> Option<usize> {
    let mut quote = None;
    for (i, c) in line.char_indices() {
        match (quote, c) {
            (None, '=') => return Some(i),
            (None, '"' | '\'') => quote = Some(c),
            (Some(q), c) if q == c => quote = None,
            _ => {}
        }
    }
    None
}

pub fn write(text: &str, path: &Path, value: Option<&Value>, style: Style) -> Result<String> {
    let (sheet, way) = (Sheet::read(text)?, path.parts());
    if let Some(holder) = sheet.all.iter().find(|s| way.len() > s.path.len() && way.starts_with(&s.path)) {
        return inside(text, holder, &way[holder.path.len()..], value, &[]);
    }
    let same = sheet.all.iter().find(|s| s.path == way);
    match (value, same) {
        (Some(_), Some(same)) => inside(text, same, &[], value, style.fields),
        (Some(value), None) => {
            let rest = without(text, &sheet.below(way));
            Ok(insert(&rest, &Sheet::read(&rest)?, way, value, style))
        }
        (None, _) => Ok(without(text, &sheet.below(way))),
    }
}
fn without(text: &str, gone: &[Range<usize>]) -> String {
    let (mut out, mut at) = (String::with_capacity(text.len()), 0);
    for range in gone {
        out.push_str(&text[at..range.start.max(at)]);
        at = range.end.max(at);
    }
    out + &text[at..]
}
fn inside(text: &str, of: &Statement, rest: &[String], value: Option<&Value>, fields: &[String]) -> Result<String> {
    let old = &text[of.name.end..of.whole.end];
    let mut doc: DocumentMut = format!("x{old}").parse().map_err(|e| anyhow!("{e}"))?;
    let mut at = doc.as_item_mut();
    let mut last = "x";
    for part in rest {
        if value.is_none() && at.as_table_like().is_some_and(|t| t.get(last).is_none()) {
            return Ok(text.into());
        }
        at = step(at, last)?;
        last = part;
    }
    match (value.filter(|v| v.is_object() && !fields.is_empty()), at.get_mut(last).and_then(Node::as_value_mut)) {
        (Some(value), Some(old)) => {
            let mut new: toml_edit::Value = table(value, fields).parse().map_err(|e: TomlError| anyhow!("{e}"))?;
            *new.decor_mut() = old.decor().clone();
            *old = new;
        }
        _ => put(at, last, value)?,
    }
    let new = doc.to_string();
    let new = new.strip_prefix('x').context("the line lost its key")?.trim_end_matches(['\r', '\n']);
    let end = &old[old.trim_end_matches(['\r', '\n']).len()..];
    Ok(format!("{}{new}{end}{}", &text[..of.name.end], &text[of.whole.end..]))
}
fn insert(text: &str, sheet: &Sheet, way: &[String], value: &Value, style: Style) -> String {
    let fits = |s: &Section| s.path.is_empty() || (!s.list && s.path.len() < way.len() && way.starts_with(&s.path));
    let deepest = (0..sheet.sections.len()).filter(|i| fits(&sheet.sections[*i]));
    let section = deepest.max_by_key(|i| (sheet.sections[*i].path.len(), std::cmp::Reverse(*i))).unwrap_or(0);
    let depth = sheet.sections[section].path.len();
    let shared = |s: &Statement| s.path.iter().zip(way).take_while(|(a, b)| a == b).count();
    let here = || sheet.all.iter().filter(move |s| s.section == section);
    let kin = here().filter(|s| shared(s) > depth).max_by_key(|s| shared(s));
    let rank = schema::order(&way[depth]);
    let near = kin.or_else(|| here().filter(|s| depth > 0 || schema::order(&s.path[0]) <= rank).last());
    let rest = &way[depth..];
    let line = if style.dotted || rest.len() == 1 || kin.is_some() {
        format!("{} = {}", dotted(way, depth), table(value, style.fields))
    } else {
        let nested = rest[1..].iter().rev().fold(value.clone(), |v, k| Map::from_iter([(k.clone(), v)]).into());
        format!("{} = {}", key(&rest[0]), table(&nested, style.fields))
    };
    let indent = near.or(here().next()).map_or("", |s| &text[s.whole.start..s.name.start]);
    let at = near.map_or(sheet.sections[section].body, |s| s.whole.end);
    let end = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let (front, back) = text.split_at(at);
    if front.ends_with('\n') {
        format!("{front}{indent}{line}{end}{back}")
    } else {
        format!("{front}{end}{indent}{line}{back}")
    }
}
fn dotted(way: &[String], from: usize) -> String {
    let one = |i: usize| {
        let plain = !way[i].contains(['"', '\\']) && !way[i].chars().any(char::is_control);
        if i == 1 && way[0] == "set" && plain { format!("\"{}\"", way[i]) } else { key(&way[i]) }
    };
    (from..way.len()).map(one).collect::<Vec<_>>().join(".")
}
fn table(value: &Value, fields: &[String]) -> String {
    let Some(all) = value.as_object().filter(|o| !o.is_empty() && !fields.is_empty()) else {
        return write_value(value);
    };
    let mut all: Vec<(&String, &Value)> = all.iter().filter(|(_, v)| !v.is_null()).collect();
    all.sort_by_key(|(k, _)| fields.iter().position(|f| f == *k).unwrap_or(fields.len()));
    let all: Vec<String> = all.iter().map(|(k, v)| format!("{} = {}", key(k), write_value(v))).collect();
    format!("{{ {} }}", all.join(", "))
}
pub fn renamed(text: &str, from: &[String], to: &[String]) -> Result<String> {
    let sheet = Sheet::read(text)?;
    let new = |path: &[String]| [to, &path[from.len()..]].concat();
    let mut edits: Vec<(Range<usize>, String)> = vec![];
    for s in sheet.sections.iter().filter(|s| s.path.starts_with(from)) {
        let first = text[s.name.clone()].split('.').next().unwrap_or_default().trim().to_string();
        edits.push((s.name.clone(), format!("{first}.{}", dotted(&new(&s.path), 0))));
    }
    for s in sheet.all.iter().filter(|s| s.path.starts_with(from)) {
        let depth = sheet.sections[s.section].path.len();
        if depth < from.len() {
            edits.push((s.name.clone(), dotted(&new(&s.path), depth)));
        }
    }
    edits.sort_by_key(|e| std::cmp::Reverse(e.0.start));
    let mut out = text.to_string();
    edits.into_iter().for_each(|(at, new)| out.replace_range(at, &new));
    Ok(out)
}
pub fn line_of(text: &str, way: &[String]) -> Option<usize> {
    let sheet = Sheet::read(text).ok()?;
    let of = |s: &&Statement| way.starts_with(&s.path) || s.path.starts_with(way);
    let at = sheet.all.iter().find(of)?.whole.start;
    Some(text[..at].matches('\n').count())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const T: &str = concat!(
        "# Mühle\n[[object]] # hier\n\tname = \"mühle\"\n\tlight.power = 3 # warm\n\n",
        "\t# Ort\n\tpos=[1,2,\n\t\t3] # deep\n\tlight.range = 7\n",
    );

    fn done(text: &str, path: &str, value: Option<Value>, dotted: bool) -> String {
        let style = Style { dotted, fields: &["kind".into(), "power".into()] };
        write(text, &Path::parse(path).unwrap(), value.as_ref(), style).unwrap()
    }

    #[test]
    fn only_the_one_statement_changes() {
        let to = |a: &str, b: &str| T.replacen(a, b, 1);
        assert_eq!(done(T, "light.power", Some(json!(4)), false), to("= 3 #", "= 4 #"));
        assert_eq!(done(T, "pos.1", Some(json!(5)), false), to("[1,2,", "[1,5,"));
        assert_eq!(done(T, "light.range", None, false), to("\tlight.range = 7\n", ""));
        assert_eq!(done(T, "light.kind", Some(json!("spot")), false), format!("{T}\tlight.kind = \"spot\"\n"));
        assert_eq!(done(T, "rot", Some(json!(9)), false), to("3] # deep\n", "3] # deep\n\trot = 9\n"));
        assert_eq!(done(T, "nothing.here", None, false), T);
    }
    #[test]
    fn a_whole_component_replaces_its_lines() {
        let new = done(T, "light", Some(json!({"power": 1, "kind": "spot"})), false);
        assert!(new.ends_with("3] # deep\n\tlight = { kind = \"spot\", power = 1 }\n"), "{new}");
        assert!(!done(T, "light", None, false).contains("light"));
    }
    #[test]
    fn new_keys_look_like_the_file() {
        let t = "[[object]]\nname = \"taxi\"\nprefab = \"car\"\n";
        let one = done(t, "set.\"lamp_l\".light.power", Some(json!(90)), true);
        assert_eq!(one, format!("{t}set.\"lamp_l\".light.power = 90\n"));
        assert_eq!(done(t, "light.power", Some(json!(90)), false), format!("{t}light = {{ power = 90 }}\n"));
        assert_eq!(done("[root]", "glow", Some(json!(2)), false), "[root]\nglow = 2");
        let sub = "[[object]]\nname = \"a\"\n[object.light]\npower = 1\n\n";
        let new = "[[object]]\nname = \"a\"\n[object.light]\npower = 1\nrange = 2\n\n";
        assert_eq!(done(sub, "light.range", Some(json!(2)), false), new);
        assert_eq!(done(sub, "glow", Some(json!(2)), false), sub.replace("\"a\"\n", "\"a\"\nglow = 2\n"));
        assert_eq!(done(sub, "light", None, false), "[[object]]\nname = \"a\"\n\n");
    }
    #[test]
    fn a_child_gets_a_new_name_in_every_line() {
        let t = concat!(
            "[[object]]\nset.\"lamp\".glow = 1 # one\npos = [0, 0, 0]\n",
            "set.lamp.light.power = 2\n[object.set.lamp.fire]\nx = 1\n",
        );
        let way = |t: &str| Path::parse(t).unwrap().parts().to_vec();
        let new = renamed(t, &way("set.lamp"), &way("set.\"arm/lamp\"")).unwrap();
        let want = concat!(
            "[[object]]\nset.\"arm/lamp\".glow = 1 # one\npos = [0, 0, 0]\n",
            "set.\"arm/lamp\".light.power = 2\n[object.set.\"arm/lamp\".fire]\nx = 1\n",
        );
        assert_eq!(new, want);
    }
}
