//! Was andere geändert haben, ein Agent oder ein Texteditor: Ding für Ding ansehen, behalten oder zurücknehmen.
use crate::{
    action::Action,
    editor::Cx,
    panel::{Home, Panel, PanelInfo},
    theme::{self, icons, widgets},
};
use egui::{Color32, Frame, Label, Margin, RichText, ScrollArea, Sense, Stroke, Ui};
use skald_edit::{Foreign, ThingId, Value};
use std::collections::{HashMap, HashSet};

pub const PANEL: PanelInfo = PanelInfo {
    id: "review",
    title: "Review",
    icon: icons::ROBOT,
    help: "What an agent or another program changed: look at it, keep it or take it back",
    home: Home::Right,
    actions: &[
        Action::new("review.keep", "Keep everything others changed", "", |cx| cx.ed.review = Default::default())
            .icon(icons::CHECKS)
            .when(|cx| !cx.ed.review.is_empty()),
        Action::new("review.back", "Take back everything others changed", "", |cx| {
            let all: Vec<Foreign> = cx.ed.review.list.clone();
            back(cx, &all);
        })
        .icon(icons::ARROW_U_UP_LEFT)
        .when(|cx| !cx.ed.review.is_empty()),
    ],
    make: || Box::new(Review),
};

/// Noch nicht Durchgesehenes, das Älteste zuerst
#[derive(Default)]
pub struct Pending {
    pub list: Vec<Foreign>,
    ids: HashSet<ThingId>,
}
impl Pending {
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }
    pub fn has(&self, t: ThingId) -> bool {
        self.ids.contains(&t)
    }
    /// Neues dazunehmen. Wer dasselbe Ding zweimal ändert, steht nur einmal da
    pub fn add(&mut self, new: Vec<Foreign>) {
        let mut at: HashMap<ThingId, usize> = self.list.iter().enumerate().map(|(k, f)| (f.thing, k)).collect();
        for f in new {
            match at.get(&f.thing) {
                Some(k) => self.list[*k].join(f),
                None => {
                    at.insert(f.thing, self.list.len());
                    self.list.push(f);
                }
            }
        }
        self.list.retain(|f| !f.is_nothing());
        self.ids = self.list.iter().map(|f| f.thing).collect();
    }
    pub fn done(&mut self, t: ThingId) {
        self.list.retain(|f| f.thing != t);
        self.ids.remove(&t);
    }
}

fn back(cx: &mut Cx, all: &[Foreign]) {
    // Rückwärts: Was zuletzt kam, geht zuerst
    let label = if all.len() == 1 { "Take back a change".into() } else { format!("Take back {} changes", all.len()) };
    if cx.ed.edit(&label, |p| all.iter().rev().try_for_each(|f| p.take_back(f))).is_some() {
        all.iter().for_each(|f| cx.ed.review.done(f.thing));
    }
}

/// So viele Karten auf einmal: Ein Agent kann Tausende Dinge ändern
const SHOWN: usize = 100;

struct Review;
impl Panel for Review {
    fn margin(&self) -> i8 {
        6
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let n = cx.ed.review.list.len();
        let list: Vec<Foreign> = cx.ed.review.list.iter().take(SHOWN).cloned().collect();
        if list.is_empty() {
            let more = "When an agent changes a file, every thing it touched appears here, with keep and undo";
            return widgets::empty(ui, icons::ROBOT, "Nothing to look at", more);
        }
        ui.horizontal(|ui| {
            ui.label(theme::strong(if n == 1 { "1 change".into() } else { format!("{n} changes") }));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Keep all").clicked() {
                    cx.ed.run("review.keep");
                }
                if ui.button("Take all back").clicked() {
                    cx.ed.run("review.back");
                }
            });
        });
        ui.add_space(4.0);
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let mut file = "";
            for f in &list {
                if f.file != file {
                    file = &f.file;
                    ui.add_space(4.0);
                    ui.label(RichText::new(format!("{}  {file}", icons::FILE_TEXT)).size(11.5).color(theme::FAINT));
                }
                card(ui, cx, f);
            }
            if n > SHOWN {
                ui.add_space(6.0);
                ui.weak(format!("{} more follow once these are decided", n - SHOWN));
            }
        });
    }
}
fn card(ui: &mut Ui, cx: &mut Cx, f: &Foreign) {
    let (word, color, icon) = match (f.added(), f.removed()) {
        (true, _) => ("new", theme::GOOD, icons::PLUS_CIRCLE),
        (_, true) => ("deleted", theme::BAD, icons::MINUS_CIRCLE),
        _ => ("changed", theme::AGENT, icons::PENCIL_SIMPLE),
    };
    let here = cx.ed.select.primary().is_some_and(|i| i.thing == f.thing);
    let line = Stroke::new(1.0, if here { theme::AGENT } else { theme::LINE });
    let look = Frame::new().fill(theme::RAISED).stroke(line).corner_radius(6).inner_margin(Margin::same(8));
    look.outer_margin(Margin::symmetric(0, 2)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(RichText::new(icon).size(15.0).color(color));
            let name = if f.removed() {
                f.name().unwrap_or_else(|| format!("[{}]", f.key))
            } else {
                cx.ed.docs.name(f.thing.into())
            };
            let title = Label::new(theme::strong(name).color(theme::BRIGHT)).truncate().sense(Sense::click());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::mini(ui, icons::CHECK, "Keep it").clicked() {
                    cx.ed.review.done(f.thing);
                }
                if widgets::mini(ui, icons::ARROW_U_UP_LEFT, "Take it back. Your own changes stay").clicked() {
                    back(cx, std::slice::from_ref(f));
                }
                ui.label(RichText::new(word).size(11.5).color(color));
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    if ui.add(title).on_hover_text("Show it").clicked() && !f.removed() {
                        crate::inside::make_way(cx, f.thing);
                        cx.ed.select.only(f.thing);
                        cx.ed.run("view.focus");
                    }
                });
            });
        });
        for (key, was, is) in f.keys().iter().take(if f.added() || f.removed() { 5 } else { 14 }) {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let text = |t: String, c: Color32| RichText::new(t).size(11.5).color(c);
                ui.label(text(key.clone(), theme::WEAK));
                if !f.added() {
                    ui.label(text(short(was), theme::FAINT));
                }
                if !f.added() && !f.removed() {
                    ui.label(text(icons::ARROW_RIGHT.into(), theme::FAINT));
                }
                if !f.removed() {
                    ui.label(text(short(is), theme::CODE));
                }
            });
        }
    });
}
/// Ein Wert auf einer halben Zeile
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
