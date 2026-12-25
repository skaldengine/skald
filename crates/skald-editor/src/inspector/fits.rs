use skald_edit::Project;
use skald_edit::{Item, Value};

const RULES: &[(&str, &str, &str, &[&str])] = &[
    ("light", "kind", "dir", &["spot", "rect", "disc", "tube"]),
    ("light", "kind", "target", &["spot", "rect", "disc", "tube"]),
    ("light", "kind", "outer", &["spot"]),
    ("light", "kind", "inner", &["spot"]),
    ("light", "kind", "roll", &["spot", "rect", "tube"]),
    ("light", "kind", "size", &["rect", "disc", "tube"]),
    ("light", "kind", "two_sided", &["rect", "disc"]),
    ("light", "kind", "radius", &["point", "spot", "tube"]),
    ("joint", "kind", "to", &["spring", "rope"]),
    ("joint", "kind", "length", &["spring", "rope"]),
    ("joint", "kind", "axis", &["hinge", "slider", "ball"]),
    ("joint", "kind", "limit", &["hinge", "slider", "ball"]),
    ("joint", "kind", "swing", &["ball"]),
    ("joint", "kind", "friction", &["hinge", "slider", "ball"]),
    ("joint", "kind", "target", &["hinge", "slider"]),
    ("joint", "kind", "speed", &["hinge", "slider"]),
    ("joint", "kind", "force", &["hinge", "slider"]),
    ("joint", "kind", "stiffness", &["hinge", "slider", "spring"]),
    ("joint", "kind", "damping", &["hinge", "slider", "spring"]),
    ("collider", "shape", "size", &["box", "sphere", "capsule", "cylinder"]),
];
const ALSO: &[(&str, &[&str])] =
    &[("dir", &["texture", "inner"]), ("target", &["texture", "inner"]), ("roll", &["texture"]), ("outer", &["inner"])];

pub fn fits(p: &Project, i: Item, kind: &str, path: &str) -> bool {
    let (table, last) = path.rsplit_once('.').unwrap_or((kind, path));
    let name = table.rsplit('.').next().unwrap_or(table);
    let Some(r) = RULES.iter().find(|r| r.0 == name && r.2 == last) else { return true };
    let at = |k: &str| path.strip_suffix(last).map(|t| format!("{t}{k}")).unwrap_or_default();
    let shape = p.value(i, &at(r.1)).as_ref().and_then(Value::as_str).map(String::from);
    let has = |k: &str| p.get(i, &at(k)).is_some();
    let also = ALSO.iter().find(|a| a.0 == last).is_some_and(|a| a.1.iter().any(|k| has(k)));
    shape.is_none_or(|s| r.3.contains(&&s[..])) || also || has(last)
}
