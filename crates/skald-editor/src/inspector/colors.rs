//! Farben, die leuchten können: Farbe, Helligkeit und Deckung nebeneinander. Und mehrere Farben zur Auswahl.
use super::{form::Change, value::tidy};
use crate::theme::{icons, widgets};
use egui::{DragValue, Ui, vec2};
use skald_edit::{Value, json};

fn read(v: &Value) -> [f32; 3] {
    [0, 1, 2].map(|i| v[i].as_f64().unwrap_or(0.0) as f32)
}
fn top(c: [f32; 3]) -> f32 {
    c.iter().fold(0.0f32, |a, b| a.max(*b))
}
/// Das Farbfeld. Was über 1 leuchtet, behält beim Wählen seine Helligkeit
fn pick(ui: &mut Ui, c: &mut [f32; 3]) -> bool {
    let bright = top(*c).max(1.0);
    let mut unit = c.map(|x| x / bright);
    let new = egui::color_picker::color_edit_button_rgb(ui, &mut unit).changed();
    if new {
        *c = unit.map(|x| x * bright);
    }
    new
}
fn list(c: [f32; 3]) -> Vec<Value> {
    c.iter().map(|x| tidy(*x as f64)).collect()
}
/// `[r, g, b, Deckung]`
pub fn bright(ui: &mut Ui, v: &Value, same: bool) -> Option<Change> {
    let (mut c, mut cover) = (read(v), v[3].as_f64().unwrap_or(1.0));
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let w = ui.available_width();
        ui.spacing_mut().interact_size = vec2((w - 118.0).max(24.0), 18.0);
        changed |= pick(ui, &mut c);
        ui.spacing_mut().interact_size = vec2(54.0, 20.0);
        let (old, mut b) = (top(c), top(c));
        let d = DragValue::new(&mut b).range(0.0..=2000.0).speed(old.max(0.1) * 0.01).max_decimals(2).prefix("×");
        // Was außerhalb steht, bleibt so, bis jemand daran zieht. Sonst änderte Ansehen die Datei
        if ui.add(d.clamp_existing_to_range(false)).on_hover_text("Brightness. Above 1 it glows").changed() {
            c = if old > 0.0 { c.map(|x| x / old * b) } else { [b; 3] };
            changed = true;
        }
        let d = DragValue::new(&mut cover).range(0.0..=1.0).speed(0.005).max_decimals(3);
        let d = d.clamp_existing_to_range(false);
        changed |= ui.add(d).on_hover_text("How much it covers what is behind").changed();
        if !same {
            ui.weak("—");
        }
    });
    let mut out = list(c);
    out.push(tidy(cover));
    changed.then_some(Change::All(Value::Array(out)))
}
/// `[[r, g, b], …]`
pub fn many(ui: &mut Ui, v: &Value, same: bool) -> Option<Change> {
    if !same {
        ui.weak("different colours");
        return None;
    }
    let mut all: Vec<[f32; 3]> = v.as_array().map(|a| a.iter().map(read).collect()).unwrap_or_default();
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let w = (ui.available_width() - 56.0) / all.len().max(1) as f32 - 2.0;
        ui.spacing_mut().interact_size = vec2(w.clamp(12.0, 34.0), 18.0);
        for (i, c) in all.iter_mut().enumerate() {
            changed |= ui.push_id(i, |ui| pick(ui, c)).inner;
        }
        if widgets::mini(ui, icons::PLUS, "One more colour").clicked() {
            all.push(all.last().copied().unwrap_or([1.0; 3]));
            changed = true;
        }
        if !all.is_empty() && widgets::mini(ui, icons::MINUS, "Remove the last colour").clicked() {
            all.pop();
            changed = true;
        }
    });
    changed.then(|| Change::All(json!(all.iter().map(|c| list(*c)).collect::<Vec<_>>())))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn looking_at_a_colour_does_not_change_it() {
        // Über den Grenzen der Felder: 3000 hell und mehr als ganz deckend
        let v = json!([3000, 1.5, 0, 1.5]);
        egui::__run_test_ui(|ui| assert!(bright(ui, &v, true).is_none()));
    }
}
