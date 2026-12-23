//! Tabellen in einer Liste, die zu einem Ding gehören: Räder eines Wagens, Nadeln eines Tuchs. Jede ist ein Klappfeld.
use super::{
    form,
    hints::Hint::{self, *},
    schema::{self, Field, Row},
};
use crate::{
    asset::AssetKind,
    editor::Cx,
    theme::{self, icons, widgets},
};
use egui::{RichText, Ui};
use skald_edit::{Item, Value, json};

const EDGES: &[&str] = &["top", "bottom", "left", "right", "front", "back", "corners"];
const METRES: Hint = Step(0.01, " m");

/// Felder eines Eintrags: Schlüssel, Name, Abschnitt, Aussehen, Vorgabe, Erklärung
fn rows(kind: &str) -> Vec<Row> {
    match kind {
        "wheel" => vec![
            ("model", "Model", "", Asset(AssetKind::Model), json!(""), "Its axle lies along x"),
            ("at", "Centre", "", METRES, json!([0, 0, 0]), "Of the wheel at rest, in the axes of the vehicle"),
            ("radius", "Radius", "", Range(0.05, 2.0, " m"), json!(0.35), "From the axle to the ground"),
            ("steer", "Steers", "", Auto, json!(false), ""),
            ("drive", "Is driven", "", Auto, json!(true), "Off: it only rolls"),
            ("turn", "Model turned by", "", Range(-180.0, 180.0, "°"), json!(0), "180 for the other side"),
        ],
        _ => vec![
            (
                "edge",
                "Edge",
                "",
                Choice(EDGES),
                json!(""),
                "The whole edge of the model. Without one the place below counts",
            ),
            ("at", "Place", "", METRES, json!([0, 0, 0]), "In the axes of the model, when no edge is named"),
            ("radius", "Within", "", Range(0.01, 1.0, " m"), json!(0.05), "All points this close are held"),
            ("to", "Held by", "", Thing, json!(""), "A thing or name/bone, empty = the world"),
            ("name", "Name", "", Auto, json!(""), "For cloth:unpin(name) in a script"),
        ],
    }
}
/// Ein neuer Eintrag: das Gegenstück zum letzten, damit vier Räder vier Klicks sind
fn fresh(kind: &str, all: &[Value]) -> Value {
    match (kind, all.last()) {
        ("wheel", None) => json!({ "at": [-0.8, 0.35, -1.1], "steer": true }),
        ("wheel", Some(last)) => {
            let mut v = last.clone();
            let n = |k: usize| last["at"][k].as_f64().unwrap_or(0.0);
            // Links, rechts, dann die nächste Achse
            v["at"] = if n(0) < 0.0 { json!([-n(0), n(1), n(2)]) } else { json!([-n(0), n(1), -n(2)]) };
            if n(0) < 0.0 {
                v["turn"] = json!(180);
            } else if let Some(o) = v.as_object_mut() {
                ["turn", "steer"].iter().for_each(|k| drop(o.remove(*k)));
            }
            v
        }
        _ => json!({ "edge": "top" }),
    }
}
/// Womit man die Einträge auseinanderhält
fn title(kind: &str, i: usize, v: &Value) -> String {
    let t = |k: &str| v[k].as_str().unwrap_or_default().to_string();
    match kind {
        "wheel" => {
            let n = |k: usize| v["at"][k].as_f64().unwrap_or(0.0);
            let side = if n(0) < 0.0 { "left" } else { "right" };
            format!("Wheel {}, {} {side}", i + 1, if n(2) < 0.0 { "front" } else { "back" })
        }
        _ => match (t("name"), t("edge")) {
            (n, _) if !n.is_empty() => n,
            (_, e) if !e.is_empty() => format!("Edge: {e}"),
            _ => format!("Place {}", i + 1),
        },
    }
}

pub fn ui(ui: &mut Ui, cx: &mut Cx, i: Item, f: &Field, kind: &'static str) {
    let all = cx.ed.docs.p.get(i, &f.path).and_then(|v| v.as_array().cloned()).unwrap_or_default();
    let mut gone = None;
    for (k, v) in all.iter().enumerate() {
        ui.push_id((kind, k), |ui| {
            let open = widgets::section_as(ui, "entry", &title(kind, k, v), icons::DOT_OUTLINE, false, |ui| {
                if widgets::mini(ui, icons::TRASH, "Remove").clicked() {
                    gone = Some(k);
                }
            });
            if open {
                let own = schema::rows(&format!("{}.{k}", f.path), rows(kind));
                ui.spacing_mut().item_spacing.y = 1.0;
                own.iter().for_each(|f| form::row(ui, cx, &[i], f));
                ui.add_space(4.0);
            }
        });
    }
    let (name, more) = if kind == "wheel" { ("wheel", "Another wheel") } else { ("fastening", "Another fastening") };
    if ui.button(RichText::new(format!("{}  {more}", icons::PLUS)).size(12.0).color(theme::WEAK)).clicked() {
        cx.ed.edit(&format!("Add a {name}"), |p| p.insert_table(i.thing, &f.path, all.len(), fresh(kind, &all)));
    }
    if let Some(k) = gone {
        cx.ed.edit(&format!("Remove a {name}"), |p| p.unset(i.thing, &format!("{}.{k}", f.path)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn four_clicks_make_a_cart() {
        let mut all = vec![];
        for _ in 0..4 {
            all.push(fresh("wheel", &all));
        }
        let t: Vec<_> = all.iter().enumerate().map(|(i, v)| title("wheel", i, v)).collect();
        assert_eq!(t, ["Wheel 1, front left", "Wheel 2, front right", "Wheel 3, back left", "Wheel 4, back right"]);
        assert_eq!((&all[1]["turn"], &all[2]["turn"], &all[2]["steer"]), (&json!(180), &Value::Null, &Value::Null));
    }
}
