use serde_json::Value;

pub(super) fn tidy(value: Value) -> Value {
    match value {
        Value::Number(n) if n.is_f64() => {
            let short = n.as_f64().map(|x| (x as f32).to_string());
            short.and_then(|s| s.parse::<f64>().ok()).map_or(Value::Number(n), Value::from)
        }
        Value::Array(list) => list.into_iter().map(tidy).collect(),
        Value::Object(all) => all.into_iter().map(|(k, v)| (k, tidy(v))).collect(),
        other => other,
    }
}
pub(super) fn merge(old: &mut Value, new: Value) {
    match (old, new) {
        (Value::Object(old), Value::Object(new)) => {
            for (key, value) in new {
                merge(old.entry(key).or_insert(Value::Null), value);
            }
        }
        (old, new) => *old = new,
    }
}
