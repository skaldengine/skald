//! Listen von Punkten: eine Zeile je Punkt mit seinen Zahlen, dazu anhängen und entfernen.
use super::{form::Change, value::tidy};
use crate::named::Named;
use crate::theme::{self, ROW, icons, widgets};
use egui::{DragValue, Sense, Ui, vec2};
use skald_edit::{Value, json};

/// Mehr Zeilen stehen in einem Kasten, durch den man rollt
const SHOWN: usize = 8;

/// `names`: was die Zahlen eines Punktes bedeuten. Zahlen dahinter, die nicht dastehen müssen, stehen mit in der Zeile
pub fn ui(ui: &mut Ui, v: &Value, names: &'static [&'static str], same: bool) -> Option<Change> {
    let all: Vec<Value> = v.as_array().cloned().unwrap_or_default();
    let id = ui.scope_id().with("points");
    let mut open = ui.data(|d| d.get_temp(id)).unwrap_or(false);
    let mut out = None;
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            let n = match (same, all.len()) {
                (false, _) => "different lists".to_string(),
                (_, 0) => "none".into(),
                (_, 1) => "1 point".into(),
                (_, n) => format!("{n} points"),
            };
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width() - 24.0, ROW), Sense::click());
            resp.named(egui::Role::DisclosureTriangle, &n).unfolds(open);
            let ink = if resp.hovered() { theme::BRIGHT } else { theme::WEAK };
            let caret = if open { icons::CARET_DOWN } else { icons::CARET_RIGHT };
            let font = egui::FontId::proportional(12.0);
            ui.painter().text(r.left_center(), egui::Align2::LEFT_CENTER, format!("{caret}  {n}"), font, ink);
            if resp.clicked() && same {
                open = !open;
                ui.data_mut(|d| d.insert_temp(id, open));
            }
            if same && widgets::mini(ui, icons::PLUS, "Add a point after the last one").clicked() {
                ui.data_mut(|d| d.insert_temp(id, true));
                let mut new = all.clone();
                new.push(next(&all, names.len()));
                out = Some(new);
            }
        });
        if open && same && !all.is_empty() {
            let most = if all.len() > SHOWN { ROW * SHOWN as f32 } else { f32::INFINITY };
            egui::ScrollArea::vertical().max_height(most).id_salt(id).show_rows(ui, ROW, all.len(), |ui, rows| {
                for i in rows {
                    if let Some(new) = ui.push_id(i, |ui| line(ui, &all, i, names)).inner {
                        out = Some(new);
                    }
                }
            });
        }
    });
    out.map(|v| Change::All(Value::Array(v)))
}
/// Ein neuer Punkt geht in der Richtung der letzten beiden weiter
fn next(all: &[Value], k: usize) -> Value {
    let n = |p: &Value, i: usize| p[i].as_f64().unwrap_or(0.0);
    let k = all.last().and_then(|p| p.as_array()).map_or(k, |p| p.len());
    match all {
        [] => json!(vec![0; k]),
        [p] => Value::Array((0..k).map(|i| tidy(n(p, i) + if i == 0 { 1.0 } else { 0.0 })).collect()),
        [.., a, b] => Value::Array((0..k).map(|i| tidy(2.0 * n(b, i) - n(a, i))).collect()),
    }
}
fn line(ui: &mut Ui, all: &[Value], i: usize, names: &[&str]) -> Option<Vec<Value>> {
    let mut out = None;
    let k = all[i].as_array().map_or(0, |p| p.len());
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let w = (ui.available_width() - 24.0) / k.max(1) as f32 - 3.0;
        for c in 0..k {
            let mut x = all[i][c].as_f64().unwrap_or(0.0);
            let old = x;
            let name = names.get(c).copied().unwrap_or("");
            let d = DragValue::new(&mut x).speed(0.01).max_decimals(3);
            if ui.add_sized(vec2(w, ROW - 2.0), d).on_hover_text(name).changed() && x != old {
                let mut new = all.to_vec();
                new[i][c] = tidy(x);
                out = Some(new);
            }
        }
        if widgets::mini(ui, icons::TRASH, "Remove this point").clicked() {
            let mut new = all.to_vec();
            new.remove(i);
            out = Some(new);
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_new_point_continues_the_line() {
        assert_eq!(next(&[], 2), json!([0, 0]));
        assert_eq!(next(&[json!([1, 5])], 2), json!([2, 5]));
        assert_eq!(next(&[json!([1, 5]), json!([2, 7.5])], 2), json!([3, 10]));
    }
}
