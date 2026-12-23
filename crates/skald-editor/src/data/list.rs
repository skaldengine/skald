//! Tabellen der offenen Datei: welche es gibt, wie sie heißen und zu welcher Gruppe sie gehören.
use super::{edit, kinds::Kind as Sort};
use skald_edit::{Info, Kind, Project, ThingId, Value};

/// Eine Zeile in der Mitte: ein Stück der Datei oder eine Tabelle darin
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub id: ThingId,
    /// Weg im Stück: `music` in `[bus.music]`, leer: das ganze
    pub at: String,
    pub title: String,
    /// Überschrift darüber: `bus`, `goal`
    pub group: String,
    /// `[[goal]]`
    pub list: bool,
}
/// `bus` und `music` wird `bus.music`
pub fn full(a: &str, b: &str) -> String {
    if a.is_empty() || b.is_empty() { format!("{a}{b}") } else { format!("{a}.{b}") }
}
/// Hinter dem ersten Teil: `bus.music` wird `music`
pub fn rest(path: &str) -> &str {
    let quote = path.starts_with(['"', '\'']);
    let from = if quote { path[1..].find(&path[..1]).map_or(0, |i| i + 2) } else { 0 };
    path[from..].find('.').map_or("", |i| &path[from + i + 1..])
}
/// Schlüssel für einen Weg, wenn nötig in Anführungszeichen
pub fn quoted(k: &str) -> String {
    let plain = !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if plain { k.into() } else { format!("\"{}\"", k.replace('"', "")) }
}
/// Woran man eine Tabelle erkennt, die keinen Namen in der Überschrift hat
pub fn name(v: &Value) -> Option<String> {
    const KEYS: [&str; 10] = ["name", "id", "title", "key", "label", "sound", "by", "value", "kind", "text"];
    let of = |k: &str| match &v[k] {
        Value::String(t) => Some(t.clone()),
        Value::Object(o) => o.get("en").or(o.values().next())?.as_str().map(String::from),
        _ => None,
    };
    KEYS.iter().find_map(|k| of(k)).filter(|t| !t.is_empty())
}
fn table(v: &Value) -> bool {
    v.is_object() || v.as_array().is_some_and(|a| a.iter().any(|v| v.is_object()))
}
pub fn entries(p: &Project, kind: &Sort, all: &[Info]) -> Vec<Entry> {
    let mut out: Vec<Entry> = vec![];
    let none = Value::Null;
    for i in all {
        let v = p.values(i.id).unwrap_or(&none);
        let o = v.as_object().filter(|o| !o.is_empty());
        let one = |at: &str, title: String, group: &str, list: bool| Entry {
            id: i.id,
            at: at.into(),
            title,
            group: group.into(),
            list,
        };
        if i.kind == Kind::Root {
            if o.is_some() || kind.part("").is_some() || all.len() == 1 && kind.parts.is_empty() {
                out.push(one("", "General".into(), "", false));
            }
            continue;
        }
        if edit::is_list(p, i.id) {
            let nr = out.iter().filter(|e| e.group == i.key).count() + 1;
            out.push(one("", name(v).unwrap_or_else(|| format!("{} {nr}", i.key)), &i.key, true));
            continue;
        }
        // Eine Tabelle voller Tabellen, `[bus.music]` und `[bus.voice]`: jede für sich
        let named = kind.parts.iter().any(|q| q.shape.trim_start_matches('[').starts_with(&format!("{}.", i.key)));
        let split = kind.part(&i.key).is_none() && o.is_some_and(|o| named || o.values().all(table));
        let Some(o) = o.filter(|_| split) else {
            out.push(one("", i.key.clone(), "", false));
            continue;
        };
        if o.values().any(|v| !table(v)) {
            out.push(one("", i.key.clone(), &i.key, false));
        }
        out.extend(o.iter().filter(|(_, v)| table(v)).map(|(k, _)| one(&quoted(k), k.clone(), &i.key, false)));
    }
    // Gleiches zueinander, in der Reihenfolge, in der es zum ersten Mal vorkommt
    let mut first: Vec<String> = vec![];
    for e in &out {
        if !first.contains(&e.group) {
            first.push(e.group.clone());
        }
    }
    out.sort_by_key(|e| first.iter().position(|g| *g == e.group));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paths_are_taken_apart() {
        assert_eq!((rest("bus.music.eq"), rest("bus"), rest("\"a.b\".c")), ("music.eq", "", "c"));
        assert_eq!((quoted("a_b"), quoted("boot/stone")), ("a_b".into(), "\"boot/stone\"".into()));
    }
}
