use egui::{Color32, Rgba};
use skald_edit::{PlayChange, PlayWhat, Value};

pub fn words(l: &PlayChange) -> (String, Option<String>) {
    let says = |t: &str| (String::new(), Some(t.to_string()));
    match &l.what {
        PlayWhat::Key(key) => (key.clone(), None),
        PlayWhat::Rows => ("rows".into(), None),
        PlayWhat::Text => ("text".into(), Some("changed".into())),
        PlayWhat::Added => says("new"),
        PlayWhat::Removed => says("deleted"),
        PlayWhat::Moved(to) => says(&format!("moved to {to}")),
        PlayWhat::Order => says("order of the objects"),
        PlayWhat::NewFile => says("new file"),
        PlayWhat::NoFile => says("file deleted"),
    }
}
pub fn meanwhile(l: &PlayChange, other: &Value) -> String {
    match (&l.what, other) {
        (PlayWhat::Key(_), Value::Null) => "someone else took it away in the meantime".into(),
        (PlayWhat::Key(_), v) => format!("someone else set {} in the meantime", short(v)),
        _ => "someone else changed it in the meantime".into(),
    }
}
pub fn swatch(key: &str, v: &Value) -> Option<Color32> {
    let last = key.rsplit('.').next()?;
    let part = |i: usize| v.get(i)?.as_f64().map(|v| v as f32);
    let is_color = ["color", "tint"].iter().any(|k| last.contains(k)) && matches!(v.as_array()?.len(), 3 | 4);
    let c = is_color.then_some([part(0)?, part(1)?, part(2)?])?;
    let top = c.into_iter().fold(1.0, f32::max);
    Some(Rgba::from_rgb(c[0] / top, c[1] / top, c[2] / top).into())
}
pub fn short(v: &Value) -> String {
    let text = match v {
        Value::Null => return "–".into(),
        Value::String(t) => t.lines().next().unwrap_or_default().to_string(),
        v => v.to_string(),
    };
    if text.chars().count() > 40 { text.chars().take(38).chain(" …".chars()).collect() } else { text }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn colors_are_shown_as_colors() {
        assert_eq!(swatch("light.color", &json!([1, 0, 0])), Some(Color32::from_rgb(255, 0, 0)));
        assert_eq!(swatch("light.color", &json!([4, 0, 0])), Some(Color32::from_rgb(255, 0, 0)));
        assert_eq!(swatch("pos", &json!([1, 0, 0])), None);
        assert_eq!(swatch("light.color", &json!("red")), None);
    }
    #[test]
    fn long_values_fit_into_their_column() {
        assert_eq!((short(&Value::Null), short(&json!([1, 2.5]))), ("–".into(), "[1,2.5]".into()));
        assert!(short(&json!("ä".repeat(90))).chars().count() <= 40);
    }
}
