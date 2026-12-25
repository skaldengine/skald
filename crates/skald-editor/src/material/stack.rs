//! Weitere Lagen übereinander, jede mit ihren Bedingungen: Moos vom Fuß herauf, Putz in Flecken, Schmutz in Fugen.
use super::fields;
use crate::{
    editor::Cx,
    inspector::{form, value::tidy},
    theme::{self, icons, widgets},
};
use egui::{Align, ComboBox, DragValue, Layout, RichText, Ui};
use skald_edit::{ThingId, Value, json};
use skald_render::MOST_LAYERS;

/// Bedingung: Name im Text, Name hier, von, bis, Einheit, was der Wert ist
struct Kind {
    by: &'static str,
    title: &'static str,
    from: f64,
    to: f64,
    unit: &'static str,
    help: &'static str,
}
const fn kind(
    by: &'static str,
    title: &'static str,
    (from, to): (f64, f64),
    unit: &'static str,
    help: &'static str,
) -> Kind {
    Kind { by, title, from, to, unit, help }
}
const KINDS: &[Kind] = &[
    kind("ground", "Height above the ground", (0.9, 0.1), " m", "Metres above the ground, or above the model's origin"),
    kind("slope", "Faces up", (0.5, 0.8), "", "1 = faces up, 0 = a wall, −1 = a ceiling"),
    kind("noise", "Patches", (0.45, 0.55), "", "Around 0.5: a narrow range gives clear patches on half of it"),
    kind("cavity", "Corners and joints", (0.3, 0.7), "", "1 = deep inside a corner"),
    kind("relief", "Relief of what is below", (0.9, 0.3), "", "0 = joint, 1 = top"),
    kind("edge", "Edges", (0.3, 0.7), "", "Blue of the vertex colours, which generated models use for edges"),
    kind("picture", "Mask of its texture", (0.3, 0.7), "", "The picture <texture>_mask.png"),
    kind("wet", "Wet", (0.2, 0.8), "", "How wet the scene or the character is"),
    kind("snow", "Snow lies", (0.1, 0.6), "", "How much snow lies"),
    kind(
        "seed",
        "Only some things",
        (0.6, 0.7),
        "",
        "A random number for each thing: 0.6 to 0.7 gives it to every third",
    ),
    kind("red", "Vertex colour red", (0.3, 0.7), "", ""),
    kind("green", "Vertex colour green", (0.3, 0.7), "", ""),
    kind("blue", "Vertex colour blue", (0.3, 0.7), "", ""),
    kind("alpha", "Vertex colour alpha", (0.3, 0.7), "", ""),
];
const MOST_TERMS: usize = 4;

/// Was jemand mit einer Lage vorhat
enum Do {
    Move(usize, usize),
    Drop(usize),
    Copy(usize),
}

pub fn ui(ui: &mut Ui, cx: &mut Cx, id: ThingId) {
    let all = cx.ed.docs.p.get(id, "layers").and_then(|v| v.as_array().cloned()).unwrap_or_default();
    ui.add_space(8.0);
    let mut more = false;
    ui.horizontal(|ui| {
        ui.label(theme::strong("Layers on top"));
        ui.label(RichText::new(format!("{} of {MOST_LAYERS}", all.len())).size(11.0).color(theme::FAINT));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let room = all.len() < MOST_LAYERS;
            more = ui.add_enabled_ui(room, |ui| widgets::mini(ui, icons::PLUS, "Another layer on top")).inner.clicked();
        });
    });
    if all.is_empty() {
        let t =
            "Moss from the foot up, plaster in patches, dirt in the joints: each layer has a texture and conditions";
        ui.label(RichText::new(t).size(11.5).color(theme::FAINT));
    }
    let mut what = None;
    // Oben liegt, was zuletzt gezeichnet wird, also steht es auch hier oben
    for (i, l) in all.iter().enumerate().rev() {
        ui.push_id(("layer", i), |ui| what = layer(ui, cx, id, i, all.len(), l).or(what.take()));
    }
    if more {
        let set = cx.ed.docs.p.get(id, "a.set").unwrap_or(json!("rock"));
        let new = json!({ "a": { "set": set }, "where": [term(&KINDS[0])] });
        cx.ed.edit("Add a layer", |p| p.insert_table(id, "layers", all.len(), new));
    }
    match what {
        Some(Do::Move(a, b)) => {
            cx.ed.edit("Move a layer", |p| p.move_item(id, "layers", a, b));
        }
        Some(Do::Drop(i)) => {
            cx.ed.edit("Remove a layer", |p| p.unset(id, &format!("layers.{i}")));
        }
        Some(Do::Copy(i)) => {
            cx.ed.edit("Duplicate a layer", |p| p.insert_table(id, "layers", i + 1, all[i].clone()));
        }
        None => {}
    }
}
fn layer(ui: &mut Ui, cx: &mut Cx, id: ThingId, i: usize, n: usize, l: &Value) -> Option<Do> {
    let mut out = None;
    let set = l["a"]["set"].as_str().unwrap_or("rock");
    let title = format!("{}  {set}", i + 1);
    let open = widgets::section_as(ui, "layer", &title, icons::STACK, false, |ui| {
        ui.spacing_mut().item_spacing.x = 1.0;
        if widgets::mini(ui, icons::TRASH, "Remove this layer").clicked() {
            out = Some(Do::Drop(i));
        }
        if n < MOST_LAYERS && widgets::mini(ui, icons::COPY, "Duplicate").clicked() {
            out = Some(Do::Copy(i));
        }
        if i > 0 && widgets::mini(ui, icons::ARROW_DOWN, "Further down").clicked() {
            out = Some(Do::Move(i, i - 1));
        }
        if i + 1 < n && widgets::mini(ui, icons::ARROW_UP, "Further up").clicked() {
            out = Some(Do::Move(i, i + 1));
        }
    });
    if !open {
        return out;
    }
    let at = format!("layers.{i}");
    let items = [id.into()];
    ui.spacing_mut().item_spacing.y = 1.0;
    let all = fields::layer(&at);
    all.iter().for_each(|f| form::row(ui, cx, &items, f));
    let terms = l["where"].as_array().cloned().unwrap_or_default();
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.add_space(10.0);
        let t = if terms.is_empty() { "Lies everywhere" } else { "Lies where all of this is true" };
        ui.label(RichText::new(t).size(12.0).color(theme::WEAK));
        if terms.len() < MOST_TERMS {
            add(ui, cx, id, &at, terms.len());
        }
    });
    for (k, t) in terms.iter().enumerate() {
        ui.push_id(("term", k), |ui| one(ui, cx, id, &format!("{at}.where.{k}"), t));
    }
    ui.add_space(6.0);
    out
}
fn term(k: &Kind) -> Value {
    let mut v = json!({ "by": k.by, "from": k.from, "to": k.to });
    if k.by == "noise" {
        v["size"] = json!(0.8);
    }
    v
}
fn add(ui: &mut Ui, cx: &mut Cx, id: ThingId, at: &str, n: usize) {
    ui.menu_button(RichText::new(format!("{}  Condition", icons::PLUS)).size(12.0), |ui| {
        for k in KINDS {
            if ui.button(k.title).on_hover_text(k.help).clicked() {
                cx.ed.edit("Add a condition", |p| p.insert_item(id, &format!("{at}.where"), n, term(k)));
                ui.close();
            }
        }
    });
}
/// Eine Bedingung in einer Zeile
fn one(ui: &mut Ui, cx: &mut Cx, id: ThingId, at: &str, t: &Value) {
    let by = t["by"].as_str().unwrap_or_default();
    let k = KINDS.iter().find(|k| k.by == by);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.add_space(14.0);
        let title = k.map_or(by, |k| k.title);
        let c = ComboBox::from_id_salt("by").width(150.0).selected_text(title).icon(widgets::caret);
        let c = c.show_ui(ui, |ui| KINDS.iter().find(|k| ui.selectable_label(k.by == by, k.title).clicked()));
        crate::named::Named::named(&c.response, egui::Role::ComboBox, "Condition");
        if let Some(k) = c.inner.flatten() {
            cx.ed.edit("Change a condition", |p| p.set(id, at, term(k)));
        }
        c.response.on_hover_text(k.map_or("", |k| k.help));
        let unit = k.map_or("", |k| k.unit);
        let mut number = |ui: &mut Ui, key: &str, unit: &str, tip: &str| {
            let old = t[key].as_f64().unwrap_or(1.0);
            let mut v = old;
            let d = DragValue::new(&mut v).speed(0.01).suffix(unit).max_decimals(3);
            if ui.add(d).on_hover_text(tip).changed() && v != old {
                cx.ed.step(ui.ctx(), "Change a condition", |p| p.set(id, &format!("{at}.{key}"), tidy(v)));
            }
        };
        number(ui, "from", unit, "Here the layer is absent");
        ui.label(RichText::new(icons::ARROW_RIGHT).size(11.0).color(theme::FAINT));
        number(ui, "to", unit, "Here it is complete. May be smaller than the first number");
        if by == "noise" {
            number(ui, "size", " m", "Size of the patches");
        }
        if widgets::mini(ui, icons::X, "Remove this condition").clicked() {
            cx.ed.edit("Remove a condition", |p| p.unset(id, at));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_render::{By, TermDesc};
    #[test]
    fn every_condition_is_one_the_engine_knows() {
        let all: Vec<By> = KINDS.iter().map(|k| serde_json::from_value::<TermDesc>(term(k)).unwrap().by).collect();
        assert_eq!(all.len(), By::Seed as usize + 1, "a condition of the engine is missing in KINDS");
    }
}
