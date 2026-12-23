//! Alle Felder einer Art: aus den Typen der Engine, mit Erklärung aus der Anleitung und Aussehen aus `hints`.
use super::hints::{Hint, find};
use skald_edit::{Kind, Value, schema};
use std::{collections::HashMap, sync::OnceLock};

/// Ein Feld im Inspektor
#[derive(Clone, Debug)]
pub struct Field {
    /// Weg im Text, `light.power`
    pub path: String,
    pub title: String,
    pub section: &'static str,
    pub default: Value,
    /// Aus docs/en/scene-format.md
    pub help: &'static str,
    pub hint: Hint,
}

/// `kind` ist die Art, `key` der Name der Tabelle: `entity`, `env`
pub fn fields(kind: Kind, key: &str) -> &'static [Field] {
    static ALL: OnceLock<HashMap<String, Vec<Field>>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        let mut m = HashMap::new();
        for k in skald_edit::ThingKind::ALL {
            m.insert(k.key().to_string(), collect(Kind::Thing(k), k.key()));
        }
        for t in ["env", "camera", "fire"] {
            m.insert(format!("[{t}]"), collect(Kind::Table, t));
        }
        m
    });
    let name = if kind == Kind::Table { format!("[{key}]") } else { key.into() };
    all.get(&name).map_or(&[], |v| v)
}
fn collect(kind: Kind, key: &str) -> Vec<Field> {
    let mut v = vec![];
    let Some(o) = schema::defaults(kind, key).as_object() else { return v };
    for (k, d) in o {
        // Lampe, Feuer und Festkörper dürfen fehlen, ihre Felder kennt der Inspektor trotzdem
        let whole = schema::default(kind, key, k).filter(|v| v.is_object() && !v.as_object().unwrap().is_empty());
        match whole.filter(|_| d.is_null()) {
            Some(t) => t.as_object().unwrap().iter().for_each(|(s, d)| v.push(field(key, &format!("{k}.{s}"), d))),
            None => v.push(field(key, k, d)),
        }
    }
    v.sort_by_key(|f| find(key, &f.path).map_or(usize::MAX, |h| h.0));
    v
}
fn field(kind: &str, path: &str, d: &Value) -> Field {
    let (_, section, hint) = find(kind, path).unwrap_or((0, "Other", Hint::Auto));
    let (table, last) = path.rsplit_once('.').unwrap_or((kind, path));
    Field {
        path: path.into(),
        title: title(last),
        section,
        default: d.clone(),
        help: help(table, last).or_else(|| help("entity", last)).unwrap_or_default(),
        hint,
    }
}
/// Übersetzt kurze Schlüssel in lesbare Namen
fn title(key: &str) -> String {
    const NAMES: &[(&str, &str)] = &[
        ("pos", "Position"), ("rot", "Rotation"), ("rt", "Shadows and reflections"), ("fov", "Field of view"),
        ("far", "Visible up to"), ("on", "Grows on"), ("ground", "On the ground"), ("clear", "Clarity"),
        ("snow", "Snow"), ("collide", "Collision radius"), ("sky", "Sky brightness"), ("lift", "Shadow tint"),
        ("stand_in", "Stand-in model"), ("near", "Loads within"), ("offset", "Offset"), ("path_width", "Path width"),
    ];
    if let Some(n) = NAMES.iter().find(|n| n.0 == key) {
        return n.1.into();
    }
    let t = key.replace('_', " ");
    let mut c = t.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}

/// Bedeutung eines Schlüssels, wie sie in der Anleitung steht
pub fn help(table: &str, key: &str) -> Option<&'static str> {
    static ALL: OnceLock<HashMap<(String, String), String>> = OnceLock::new();
    let all = ALL.get_or_init(|| read(include_str!("../../../../docs/en/scene-format.md")));
    all.get(&(table.into(), key.into())).map(|s| s.as_str())
}
/// Tabellen `| Key | Default | Meaning |` unter Überschriften wie `### [[entity]]: a thing`
fn read(text: &str) -> HashMap<(String, String), String> {
    let mut m = HashMap::new();
    let mut table = String::new();
    for l in text.lines() {
        if l.starts_with('#') {
            table = l.trim_start_matches('#').split('`').nth(1).unwrap_or(l.trim_matches(['#', ' '])).into();
            table = table.trim_matches(['[', ']']).to_lowercase();
        }
        let cells: Vec<&str> = l.trim().trim_matches('|').split(" | ").map(str::trim).collect();
        if !l.starts_with("| `") || cells.len() < 3 {
            continue;
        }
        let text = plain(cells[cells.len() - 1]);
        for k in cells[0].split(", ") {
            m.insert((table.clone(), k.trim_matches('`').into()), text.clone());
        }
    }
    m
}
/// Ohne Auszeichnung: `code`, [Text](Verweis)
fn plain(t: &str) -> String {
    let mut out = String::new();
    let mut rest = t.trim_matches(['|', ' ']);
    while let Some(i) = rest.find(['`', '[']) {
        out.push_str(&rest[..i]);
        let r = &rest[i..];
        if r.starts_with('[')
            && let Some((name, more)) = r[1..].split_once("](")
            && !name.contains(']')
        {
            out.push_str(name);
            rest = more.split_once(')').map_or("", |x| x.1);
        } else {
            out.push_str(if r.starts_with('[') { "[" } else { "" });
            rest = &r[1..];
        }
    }
    out + rest
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_edit::ThingKind;
    #[test]
    fn every_key_of_the_engine_has_a_place() {
        for k in ThingKind::ALL {
            let all = fields(Kind::Thing(k), k.key());
            assert!(!all.is_empty(), "{}", k.key());
            for f in all {
                assert!(f.section != "Other" || ["set", "without", "scene"].contains(&&f.path[..]), "{} {}", k.key(), f.path);
            }
        }
        let env = fields(Kind::Table, "env");
        assert!(env.len() > 25 && env.iter().all(|f| f.section != "Other"), "{env:#?}");
    }
    #[test]
    fn help_comes_from_the_manual() {
        assert_eq!(help("env", "fog"), Some("Density"));
        assert!(help("entity", "ground").unwrap().starts_with("Count pos.y"));
        assert!(help("entity", "tags").unwrap().contains("world:all(tag)"));
        let lamp = fields(Kind::Thing(ThingKind::Entity), "entity").iter().find(|f| f.path == "light.range").unwrap();
        assert!(lamp.help.starts_with("Beyond this distance") && lamp.section == "Light");
    }
}
