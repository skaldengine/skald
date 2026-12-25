//! Alle Felder einer Art: aus den Typen der Engine, mit Erklärung aus der Anleitung und Aussehen aus `hints`.
//! Tabellen in einer Tabelle (`contact`, `light`) werden zu eigenen Abschnitten, niemand muss JSON tippen.
use super::{
    help::help,
    hints::{Hint, find},
    names,
};
use skald_edit::{Kind, Value, json, schema};
use std::{collections::HashMap, sync::OnceLock};

/// Ein Feld im Inspektor
#[derive(Clone, Debug)]
pub struct Field {
    /// Weg im Text, `light.power`
    pub path: String,
    pub title: String,
    pub section: &'static str,
    /// Tabelle, die auch ganz fehlen darf: `light`
    pub part: Option<String>,
    pub default: Value,
    /// Was die Engine nimmt, wenn es keine Vorgabe gibt. Nur zum Zeigen
    pub shown: Value,
    /// Aus der Anleitung
    pub help: &'static str,
    pub hint: Hint,
}

/// Für Tabellen, die nicht in Szenen stehen: Schlüssel, Name, Abschnitt, Aussehen, was ohne Angabe gilt, Erklärung
pub type Row = (&'static str, &'static str, &'static str, Hint, Value, &'static str);
/// `at` ist die Tabelle darüber, z. B. `key.2`
pub fn rows(at: &str, rows: Vec<Row>) -> Vec<Field> {
    rows.into_iter().map(|r| row(at, r)).collect()
}
pub fn row(at: &str, r: Row) -> Field {
    let path = if at.is_empty() { r.0.to_string() } else { format!("{at}.{}", r.0) };
    let (title, section, hint, shown, help) = (r.1.to_string(), r.2, r.3, r.4, r.5);
    Field { path, title, section, part: None, default: Value::Null, shown, help, hint }
}

/// Tabellen einer Szene mit Feldern aus den Typen der Engine
const TABLES: [&str; 7] = ["env", "camera", "fire", "compute", "screen", "traffic", "key_light"];

/// `kind` ist die Art, `key` der Name der Tabelle: `entity`, `env`
pub fn fields(kind: Kind, key: &str) -> &'static [Field] {
    static ALL: OnceLock<HashMap<String, Vec<Field>>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        let mut m = HashMap::new();
        for k in skald_edit::ThingKind::ALL {
            m.insert(k.key().to_string(), collect(Kind::Thing(k), k.key()));
        }
        for t in TABLES {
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
    o.iter().for_each(|(k, d)| walk(kind, key, k, d, None, &mut v));
    let place = |f: &Field| find(key, &f.path).map_or(usize::MAX, |h| h.0);
    v.sort_by_key(place);
    // Felder einer Tabelle bleiben beieinander, auch wenn eines davon in `hints` fehlt
    let first: HashMap<&str, usize> = v.iter().rev().map(|f| (f.section, place(f))).collect();
    let first: HashMap<String, usize> = first.into_iter().map(|(k, n)| (k.into(), n)).collect();
    v.sort_by_key(|f| (first[f.section], place(f)));
    v
}
fn walk(kind: Kind, key: &str, path: &str, d: &Value, part: Option<&str>, v: &mut Vec<Field>) {
    let table = |t: &Value| t.as_object().is_some_and(|o| !o.is_empty());
    // Lampe, Feuer und Festkörper dürfen fehlen, ihre Felder kennt der Inspektor trotzdem
    let hidden = schema::default(kind, key, path).filter(|t| d.is_null() && table(t));
    let part = if hidden.is_some() { Some(path) } else { part };
    match hidden.as_ref().or(Some(d).filter(|d| table(d))).and_then(|t| t.as_object()) {
        Some(t) => t.iter().for_each(|(s, d)| walk(kind, key, &format!("{path}.{s}"), d, part, v)),
        None => v.push(field(key, path, d, part)),
    }
}
fn field(kind: &str, path: &str, d: &Value, part: Option<&str>) -> Field {
    let (_, section, hint) = find(kind, path).unwrap_or((0, "More", Hint::Auto));
    let section = names::section(kind, path).unwrap_or(section);
    let list = |k: &str| d.as_array().is_some_and(|a| a.len() == 3) && path.ends_with(k);
    Field {
        path: path.into(),
        title: names::of(kind, path),
        section,
        part: part.map(String::from),
        default: d.clone(),
        // „Nicht gesetzt“ ist bei diesen eine eigene Aussage, kein fehlender Wert
        shown: if d.is_null() && !matches!(hint, Hint::Maybe(..)) { automatic(path) } else { d.clone() },
        help: help(kind, path).unwrap_or_default(),
        hint: if hint == Hint::Auto && list("color") { Hint::Color } else { hint },
    }
}
/// Schlüssel ohne Vorgabe: was ohne sie gilt
fn automatic(path: &str) -> Value {
    match path.rsplit('.').next().unwrap_or(path) {
        "color" => json!([1.0, 0.45, 0.14]),
        "power" => json!(10),
        "inner" => json!(21),
        "visible" | "climb" => json!(false),
        "target" | "end" => json!([0, 0, 0]),
        "center" | "size" => json!([0, 0]),
        "edge" => json!("wall"),
        "curve" => json!("steady"),
        "top" | "bottom" => json!(0),
        _ => Value::Null,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_edit::ThingKind;
    #[test]
    fn every_kind_has_fields() {
        for k in ThingKind::ALL {
            assert!(!fields(Kind::Thing(k), k.key()).is_empty(), "{}", k.key());
        }
    }
    /// Kein Feld darf sein Aussehen erst als Text in Klammern finden
    #[test]
    fn nothing_is_left_as_raw_text() {
        let (mut bad, mut bare) = (vec![], vec![]);
        let all = ThingKind::ALL.iter().map(|k| (Kind::Thing(*k), k.key()));
        for (kind, key) in all.chain(TABLES.map(|t| (Kind::Table, t))) {
            for f in fields(kind, key).iter().filter(|f| f.hint == Hint::Auto && f.path != "paint") {
                let plain = match &f.shown {
                    Value::Array(a) => (1..=4).contains(&a.len()) && a.iter().all(|x| x.is_number()),
                    Value::Null | Value::Object(_) => false,
                    _ => true,
                };
                if !plain {
                    bad.push(format!("{key}.{}", f.path));
                }
            }
            let more: Vec<_> = fields(kind, key).iter().filter(|f| f.section == "More").map(|f| &f.path).collect();
            bare.extend(more.iter().map(|p| format!("{key}.{p}")));
        }
        assert!(bare.is_empty(), "{bare:?} need a line in inspector/hints");
        assert!(bad.is_empty(), "{bad:?} would show JSON");
    }
    #[test]
    fn a_motor_without_a_goal_shows_none() {
        let all = fields(Kind::Thing(ThingKind::Joint), "joint");
        assert!(all.iter().find(|f| f.path == "target").unwrap().shown.is_null());
    }
    #[test]
    fn tables_become_sections() {
        let env = fields(Kind::Table, "env");
        let creep = env.iter().find(|f| f.path == "contact.creep").unwrap();
        assert_eq!((creep.section, creep.part.as_deref()), ("Contact with the ground", Some("contact")));
        assert!(creep.help.starts_with("How high the ground itself climbs"));
        let tone = env.iter().find(|f| f.path == "grade.shadows.color").unwrap();
        assert_eq!((tone.section, tone.part.is_none(), tone.hint), ("Colour grading", true, Hint::Color));
        let lamp = fields(Kind::Thing(ThingKind::Entity), "entity").iter().find(|f| f.path == "light.range").unwrap();
        assert!(lamp.help.contains("Beyond this distance") && lamp.section == "Light");
    }
}
