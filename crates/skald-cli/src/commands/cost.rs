//! Was eine Antwort einen Agenten kostet: geschätzte Tokens ihres Texts und ihres Bildes.
use crate::client::pretty;
use serde_json::{Value, json};

/// JSON aus Zahlen und kurzen Wörtern: knapp drei Zeichen je Token
pub fn text(v: &Value) -> usize {
    (pretty(v).len() as f32 / 2.8).ceil() as usize
}
/// Bilder kosten nach Fläche, 750 Bildpunkte je Token
fn picture(w: u32, h: u32) -> usize {
    // Größere Bilder werden verkleinert, bevor ein Modell sie sieht
    let k = (1568.0 / w.max(h) as f32).min(1.0);
    ((w as f32 * k * h as f32 * k / 750.0).ceil() as usize).min(1600)
}
/// Die Antwort um `tokens` ergänzen, mit Bild auch um `picture_tokens`
pub fn noted(mut v: Value) -> Value {
    if !v.is_object() {
        return v;
    }
    let first = v["images"].as_array().into_iter().flatten().find_map(|p| p.as_str());
    if let Some((w, h)) = first.and_then(|p| image::image_dimensions(p).ok()) {
        v["picture_tokens"] = picture(w, h).into();
    }
    v["tokens"] = json!(text(&v) + 6);
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_text_and_leaves_lists_alone() {
        assert!(noted(json!({"a": "x".repeat(280)}))["tokens"].as_u64().unwrap() > 100);
        assert_eq!(noted(json!([1])), json!([1]));
        assert_eq!((picture(750, 100), picture(3840, 2160)), (100, 1600));
    }
}
