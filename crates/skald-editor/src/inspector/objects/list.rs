use crate::inspector::text;
use egui::Ui;
use skald_edit::{Value, json};

pub fn ui(ui: &mut Ui, now: &Value, same: bool) -> Option<Value> {
    text::line(ui, &shown(now), same).map(|t| read(&t))
}
fn shown(now: &Value) -> String {
    let Some(all) = now.as_array() else {
        return if now.is_null() { String::new() } else { now.to_string() };
    };
    let plain = |v: &Value| match v {
        Value::String(t) if is_plain(t) => Some(t.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    };
    let words: Option<Vec<String>> = all.iter().map(plain).collect();
    words.map_or_else(|| now.to_string(), |w| w.join(", "))
}
fn is_plain(text: &str) -> bool {
    let odd = |c: char| c == ',' || c == '[' || c == '"' || c.is_whitespace();
    !text.is_empty() && !text.contains(odd) && text.parse::<f64>().is_err()
}
fn read(text: &str) -> Value {
    if let Ok(all @ Value::Array(_)) = serde_json::from_str(text.trim()) {
        return all;
    }
    let one = |word: &str| match serde_json::from_str::<Value>(word) {
        Ok(number @ Value::Number(_)) => number,
        _ => json!(word),
    };
    let words = text.split(|c: char| c == ',' || c.is_whitespace()).filter(|w| !w.is_empty());
    words.map(one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_is_typed_without_brackets() {
        assert_eq!(shown(&json!(["x", "turn_y"])), "x, turn_y");
        assert_eq!(read("x turn_y"), json!(["x", "turn_y"]));
        assert_eq!(read("1, 2.5"), json!([1, 2.5]));
        assert_eq!(shown(&json!([[1, 2], [3, 4]])), "[[1,2],[3,4]]");
        assert_eq!(read("[[1,2],[3,4]]"), json!([[1, 2], [3, 4]]));
        assert_eq!(read(&shown(&json!(["two words", "7"]))), json!(["two words", "7"]));
        assert_eq!((shown(&Value::Null), read("")), (String::new(), json!([])));
    }
}
