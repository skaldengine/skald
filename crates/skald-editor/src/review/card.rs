use super::{
    Pick,
    reject::{accept, reject},
    ways::small,
};
use crate::{
    editor::Cx,
    named::Named,
    theme::{self, icons},
};
use egui::{Align, Color32, Frame, Label, Layout, Margin, RichText, Sense, Stroke, Ui};
use skald_edit::{Foreign, Value};

const KEYS: usize = 14;
const KEYS_OF_NEW: usize = 5;
const WHOLE: [&str; 2] = ["rows", "text"];

pub fn show(ui: &mut Ui, cx: &mut Cx, task: u64, f: &Foreign) {
    let pick: Pick = (task, f.thing);
    let (word, color, icon) = match (f.added(), f.removed()) {
        (true, _) => ("new", theme::good(), icons::PLUS_CIRCLE),
        (_, true) => ("deleted", theme::bad(), icons::MINUS_CIRCLE),
        _ => ("changed", theme::agent(), icons::PENCIL_SIMPLE),
    };
    let name =
        if f.removed() { f.name().unwrap_or_else(|| format!("[{}]", f.key)) } else { cx.ed.docs.name(f.thing.into()) };
    let here = cx.ed.select.primary().is_some_and(|i| i.thing == f.thing);
    let line = Stroke::new(1.0, if here { theme::agent() } else { theme::line() });
    let look = Frame::new().fill(theme::raised()).stroke(line).corner_radius(9).inner_margin(Margin::same(8));
    look.outer_margin(Margin::symmetric(0, 2)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let title = Label::new(theme::strong(&name).color(theme::bright())).truncate().sense(Sense::click());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if small(ui, icons::X, &format!("Reject {name}"), "Reject. Only this goes back, your work stays") {
                    reject(cx, vec![pick], None);
                }
                if small(ui, icons::CHECK, &format!("Accept {name}"), "Accept. It counts already, only the mark goes") {
                    accept(cx, &[pick], None);
                }
                ui.label(RichText::new(word).size(11.5).color(color));
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.label(RichText::new(icon).size(15.0).color(color));
                    if ui.add(title).on_hover_text("Show it").clicked() && !f.removed() {
                        crate::inside::make_way(cx, f.thing);
                        cx.ed.select.only(f.thing);
                        cx.ed.run("view.focus");
                    }
                });
            });
        });
        let keys = f.keys();
        let whole = f.added() || f.removed();
        let single = !whole && keys.len() > 1 && !keys.iter().any(|k| WHOLE.contains(&k.0.as_str()));
        for (key, was, is) in keys.iter().take(if whole { KEYS_OF_NEW } else { KEYS }) {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let text = |t: String, c: Color32| RichText::new(t).size(11.5).color(c);
                if single {
                    if small(ui, icons::CHECK, &format!("Accept {key}"), "Accept only this value") {
                        accept(cx, &[pick], Some(key));
                    }
                    if small(ui, icons::X, &format!("Reject {key}"), "Reject only this value") {
                        reject(cx, vec![pick], Some(key));
                    }
                }
                ui.label(text(key.clone(), theme::weak()));
                if !f.added() {
                    ui.label(text(short(was), theme::faint()));
                }
                if !whole {
                    ui.label(text(icons::ARROW_RIGHT.into(), theme::faint()));
                }
                if !f.removed() {
                    ui.label(text(short(is), theme::code()));
                }
            });
        }
    });
}
pub fn under(ui: &mut Ui, cx: &mut Cx, told: &super::Told, path: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.add_space(10.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let button = |ui: &mut Ui, word: &str| {
                let b = ui.small_button(word);
                b.named(egui::Role::Button, &format!("{word} {path}"));
                b.clicked()
            };
            if button(ui, "Reject") {
                reject(cx, vec![told.pick], Some(path));
            }
            if button(ui, "Accept") {
                accept(cx, &[told.pick], Some(path));
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let text = RichText::new(format!("{}: was {}", told.by.title(), told.was)).size(11.0);
                ui.add(Label::new(text.color(theme::agent())).truncate());
            });
        });
    });
}
pub fn short(v: &Option<Value>) -> String {
    let t = match v {
        None => return "–".into(),
        Some(Value::String(s)) => s.lines().next().unwrap_or_default().to_string(),
        Some(v) => v.to_string(),
    };
    if t.chars().count() > 44 { t.chars().take(42).chain(" …".chars()).collect() } else { t }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn long_values_are_cut() {
        assert_eq!(short(&None), "–");
        assert_eq!(short(&Some(json!([1, 2.5]))), "[1,2.5]");
        assert!(short(&Some(json!("ä".repeat(90)))).chars().count() < 46);
    }
}
