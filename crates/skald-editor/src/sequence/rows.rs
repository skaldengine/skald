//! Was auf der Zeitachse in welcher Zeile steht: Listen der Einstellungen, dann die Spuren.
use super::{
    add,
    cut::{Cut, LISTS, Pick, t, text},
    eval,
};
use crate::theme::icons;
use skald_edit::{ThingId, Value};

pub struct Row {
    pub icon: &'static str,
    pub title: String,
    /// Klick auf den Namen, Rechtsklick auf die Zeile fügt hier an
    pub thing: Option<ThingId>,
    pub list: &'static str,
    pub marks: Vec<(Pick, f32, String, f32)>,
    /// Verlauf als Linie dahinter, je Wert Punkte `[Sekunde, Wert]`
    pub curves: Vec<Vec<[f32; 2]>>,
}
pub fn rows(c: &Cut) -> Vec<Row> {
    let mut out = vec![];
    for (list, title) in LISTS {
        let icon = match list {
            "line" => icons::CHAT_TEXT,
            "sound" => icons::SPEAKER_HIGH,
            "face" => icons::SMILEY,
            _ => icons::APERTURE,
        };
        let mut r = Row { icon, title: title.into(), thing: None, list, marks: vec![], curves: vec![] };
        for s in &c.shots {
            for (nr, k) in s.list(list).iter().enumerate() {
                let secs = eval::num(k, "secs").unwrap_or(0.0);
                r.marks.push((Pick { thing: s.id, list, nr }, s.start + t(k), label(k), secs));
            }
        }
        if !r.marks.is_empty() {
            out.push(r);
        }
    }
    for k in &c.tracks {
        let (title, icon) = add::track(&k.kind);
        let title = if k.who.is_empty() { title.to_string() } else { k.who.clone() };
        let each = k.keys.iter().enumerate();
        let one = |(nr, v): (usize, &Value)| {
            (Pick { thing: k.id, list: "key", nr }, k.start + t(v), label(v), eval::num(v, "secs").unwrap_or(0.0))
        };
        let marks = each.map(one).collect();
        out.push(Row { icon, title, thing: Some(k.id), list: "key", marks, curves: curves(k) });
    }
    out
}
/// Zahlen einer Spur, die weich ineinander übergehen
fn curves(k: &super::cut::Track) -> Vec<Vec<[f32; 2]>> {
    if !["light", "env", "time", "fade"].contains(&k.kind.as_str()) || k.keys.len() < 2 {
        return vec![];
    }
    let (a, b) = (t(&k.keys[0]), t(&k.keys[k.keys.len() - 1]));
    let line = |n: &String| -> Vec<[f32; 2]> {
        (0..=48)
            .filter_map(|i| {
                let x = a + (b - a) * i as f32 / 48.0;
                let v = super::curve::value(&k.keys, n, x, None)?.as_f64()? as f32;
                Some([k.start + x, v])
            })
            .collect()
    };
    eval::names(&k.keys).iter().map(line).filter(|l| l.len() > 1).collect()
}
/// Was neben dem Schlüssel steht
fn label(k: &Value) -> String {
    let first = ["text", "clip", "base", "name", "express", "say", "at", "look", "mood"];
    if let Some(t) = first.iter().map(|n| text(k, n)).find(|t| !t.is_empty()) {
        return t.chars().take(40).collect();
    }
    let o = k.as_object().into_iter().flatten().filter(|(n, _)| *n != "t" && *n != "ease");
    let short = |(n, v): (&String, &Value)| match v.as_f64() {
        Some(x) => format!("{n} {}", (x * 100.0).round() / 100.0),
        None => n.clone(),
    };
    o.map(short).collect::<Vec<_>>().join("  ")
}
