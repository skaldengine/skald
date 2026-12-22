//! Antworten lesbar ausgeben.
use serde_json::{Map, Value, json};

/// 0.6200000047683716 → 0.62: Rechengenauigkeit der Engine statt Nachkommarauschen
fn tidy(v: &Value) -> Value {
    match v {
        Value::Number(n) if n.is_f64() => json!((n.as_f64().unwrap() * 1e5).round() / 1e5),
        Value::Array(a) => a.iter().map(tidy).collect(),
        Value::Object(o) => o.iter().map(|(k, v)| (k.clone(), tidy(v))).collect::<Map<_, _>>().into(),
        v => v.clone(),
    }
}
/// JSON mit einer Zeile je Angabe: gut lesbar und trotzdem kurz.
pub fn pretty(v: &Value) -> String {
    let v = &tidy(v);
    match v {
        Value::Object(o) => {
            let l: Vec<String> = o
                .iter()
                .map(|(k, v)| match v {
                    Value::Array(a) if a.iter().any(|x| x.is_object() || x.as_str().is_some_and(|s| s.len() > 30)) => {
                        format!(
                            "  {k:?}: [\n{}\n  ]",
                            a.iter().map(|x| format!("    {x}")).collect::<Vec<_>>().join(",\n")
                        )
                    }
                    v => format!("  {k:?}: {v}"),
                })
                .collect();
            format!("{{\n{}\n}}", l.join(",\n"))
        }
        v => v.to_string(),
    }
}
