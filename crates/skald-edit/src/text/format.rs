//! Werte als TOML schreiben, so knapp und lesbar, wie man sie von Hand schriebe.
use serde_json::Value;

/// Zahl ohne Nachkommaschwanz: Was genau eine `f32` ist, wird so kurz wie diese.
pub fn number(v: f64) -> String {
    let short = v as f32;
    let t = if short as f64 == v { short.to_string() } else { v.to_string() };
    match t.as_str() {
        "-0" => "0".into(),
        // Mehr Stellen hat eine ganze Zahl in TOML nicht
        _ if t.len() > 18 && !t.contains('.') => t + ".0",
        _ => t,
    }
}
/// Schlüssel, bei Bedarf in Anführungszeichen
pub fn key(k: &str) -> String {
    let bare = !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if bare { k.into() } else { text(k) }
}
fn text(t: &str) -> String {
    let long = t.contains('\n') && !t.contains("\"\"\"") && !t.contains('\\') && !t.contains('\r');
    if long {
        return format!("\"\"\"\n{t}\"\"\"");
    }
    if let Some(t) = plain(t) {
        return t;
    }
    toml_edit::Value::from(t).to_string()
}
/// Mehrere Zeilen, in denen ein `\` nur ein Zeichen ist, wie in einer Karte aus Kacheln
pub fn plain(t: &str) -> Option<String> {
    let odd = |c: char| c.is_control() && c != '\n' && c != '\t';
    let fits = t.contains('\n') && !t.contains("'''") && !t.ends_with('\'') && !t.contains(odd);
    fits.then(|| format!("'''\n{t}'''"))
}
/// Wert in einer Zeile. `null` gibt es in TOML nicht, es fällt weg.
pub fn write_value(v: &Value) -> String {
    match v {
        Value::Null => "\"\"".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => match (n.as_i64(), n.as_f64()) {
            (Some(i), _) => i.to_string(),
            (_, Some(f)) => number(f),
            _ => n.to_string(),
        },
        Value::String(t) => text(t),
        Value::Array(a) => format!("[{}]", a.iter().map(write_value).collect::<Vec<_>>().join(", ")),
        Value::Object(o) if o.is_empty() => "{}".into(),
        Value::Object(o) => {
            let all: Vec<_> = o.iter().filter(|v| !v.1.is_null()).collect();
            format!(
                "{{ {} }}",
                all.iter().map(|(k, v)| format!("{} = {}", key(k), write_value(v))).collect::<Vec<_>>().join(", ")
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn maps_stay_readable() {
        assert_eq!(write_value(&json!("a\\\n##\n")), "'''\na\\\n##\n'''");
        assert_eq!(write_value(&json!("a\n")), "\"\"\"\na\n\"\"\"");
        assert!(plain("it'''s\n").is_none() && plain("one line").is_none());
    }
    #[test]
    fn values_look_handwritten() {
        let v = json!({"pos": [0.1f32, 2.0, -3], "a b": "x\"y", "on": true, "big": 1e-7});
        assert_eq!(write_value(&v), r#"{ "a b" = 'x"y', big = 0.0000001, on = true, pos = [0.1, 2, -3] }"#);
        assert!(write_value(&json!(1e30)).parse::<toml_edit::Value>().unwrap().is_float());
    }
}
