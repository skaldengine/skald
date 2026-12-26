use super::KINDS;

fn split(inner: &str) -> Vec<&str> {
    let (mut all, mut depth, mut from) = (vec![], 0, 0);
    for (at, c) in inner.char_indices() {
        match c {
            '<' | '(' | '[' => depth += 1,
            '>' | ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                all.push(inner[from..at].trim());
                from = at + 1;
            }
            _ => {}
        }
    }
    all.push(inner[from..].trim());
    all.retain(|part| !part.is_empty());
    all
}
fn apart(rust: &str) -> (&str, Vec<&str>) {
    let (path, rest) = rust.split_once('<').map_or((rust, None), |(path, rest)| (path, rest.strip_suffix('>')));
    (path.rsplit("::").next().unwrap_or(path), rest.map(split).unwrap_or_default())
}
pub(super) fn optional(kind: String) -> String {
    match kind == "any" || kind.ends_with('?') {
        true => kind,
        false if kind.contains(" | ") => format!("({kind})?"),
        false => format!("{kind}?"),
    }
}
pub(super) fn luau(rust: &str) -> String {
    let rust = rust.trim().trim_start_matches('&').trim();
    if let Some(inner) = rust.strip_prefix('[') {
        let inner = inner.trim_end_matches(']');
        return format!("{{ {} }}", luau(inner.rsplit_once(';').map_or(inner, |(one, _)| one)));
    }
    let (name, inside) = apart(rust);
    let first = || inside.first().map_or_else(|| "any".into(), |one| luau(one));
    match name {
        "bool" => "boolean".into(),
        "f32" | "f64" | "u8" | "u16" | "u32" | "u64" | "usize" | "i8" | "i16" | "i32" | "i64" | "isize" => {
            "number".into()
        }
        "String" | "str" | "LuaString" | "BorrowedStr" => "string".into(),
        "V3" | "Vector" => "vector".into(),
        "Ink" => "{ number }".into(),
        "Function" => "((...any) -> ...any)".into(),
        "Thread" => "thread".into(),
        "Option" => optional(first()),
        "Vec" | "BTreeSet" | "HashSet" => format!("{{ {} }}", first()),
        "Box" | "Rc" | "Arc" => first(),
        "BTreeMap" | "HashMap" if inside.len() > 1 => format!("{{ [{}]: {} }}", first(), luau(inside[1])),
        _ => KINDS.iter().find(|k| k.0 == name).map_or("any", |k| k.1).into(),
    }
}
fn many(rust: &str) -> Vec<&str> {
    let rust = rust.trim();
    rust.strip_prefix('(').and_then(|r| r.strip_suffix(')')).map_or_else(|| vec![rust], split)
}
fn rest(rust: &str) -> Option<String> {
    match apart(rust) {
        ("MultiValue", _) => Some("any".into()),
        ("Variadic", inside) => Some(inside.first().map_or_else(|| "any".into(), |one| luau(one))),
        _ => None,
    }
}
pub(super) fn params(rust: &str) -> String {
    let named = many(rust).into_iter().zip('a'..='z');
    let all = named.map(|(one, name)| match rest(one) {
        Some(kind) => format!("...: {kind}"),
        None => format!("{name}: {}", luau(one)),
    });
    all.collect::<Vec<_>>().join(", ")
}
pub(super) fn result(rust: &str) -> String {
    let say = |one: &str| rest(one).map_or_else(|| luau(one), |kind| format!("...{kind}"));
    match &many(rust)[..] {
        [one] => say(one),
        all => format!("({})", all.iter().map(|one| say(one)).collect::<Vec<_>>().join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script::{Ent, V3};
    use mlua::{Function, MultiValue, Table, Value};
    use std::{any::type_name, collections::BTreeMap};

    #[test]
    fn rust_types_become_luau_types() {
        let says = [
            (type_name::<Option<f32>>(), "number?"),
            (type_name::<Vec<Ent>>(), "{ Object }"),
            (type_name::<[f32; 4]>(), "{ number }"),
            (type_name::<Option<Value>>(), "any"),
            (type_name::<Option<Vec<Option<String>>>>(), "{ string? }?"),
            (type_name::<BTreeMap<String, V3>>(), "{ [string]: vector }"),
            (type_name::<Option<Function>>(), "((...any) -> ...any)?"),
        ];
        for (rust, wanted) in says {
            assert_eq!(luau(rust), wanted, "{rust}");
        }
        assert_eq!(params(type_name::<(V3, Option<f32>, MultiValue)>()), "a: vector, b: number?, ...: any");
        assert_eq!((params(type_name::<()>()), params(type_name::<Table>())), (String::new(), "a: any".into()));
        assert_eq!(result(type_name::<()>()), "()");
        assert_eq!(result(type_name::<(f32, f32, bool)>()), "(number, number, boolean)");
        assert_eq!(result(type_name::<MultiValue>()), "...any");
    }
}
