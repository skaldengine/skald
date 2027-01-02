use super::{Sheet, Way};
use crate::{
    named::Named,
    naming::{note, place},
    theme::{self, strong, widgets},
};
use egui::{
    Align, Button, ComboBox, Frame, Key, Label, Layout, Margin, RichText, Role, ScrollArea, TextEdit, Ui, vec2,
};
use std::time::Instant;

const SHOWN: usize = 200;
const FEW: usize = 6;

impl Sheet {
    pub(super) fn show(&mut self, ui: &mut Ui) -> Option<bool> {
        let verb = match self.way {
            Way::Rename => "Rename",
            Way::Move(_) => "Move",
            Way::Delete => "Delete",
        };
        ui.add(Label::new(strong(&self.title).size(15.0).color(theme::bright())).truncate());
        ui.add_space(6.0);
        let enter = match self.way {
            Way::Rename => self.name(ui),
            Way::Move(_) => false,
            Way::Delete => {
                self.instead(ui);
                false
            }
        };
        ui.add_space(6.0);
        self.places(ui);
        self.remarks(ui);
        let wrong = self.wrong();
        if let Some(t) = wrong.as_deref().or(Some(self.error.as_str()).filter(|e| !e.is_empty())) {
            note(ui, theme::bad(), t);
        }
        let end = "The project is saved with it, also what was not saved before";
        let begin =
            if self.way == Way::Delete { "It goes to the trash, undo brings it back" } else { "Undo takes it back" };
        note(ui, theme::faint(), &format!("{begin}. {end}"));
        ui.add_space(6.0);
        let ready = self.is_ready();
        let mut out = (enter && !self.is_same()).then_some(true);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let b = Button::new(RichText::new(verb).color(theme::on_accent())).fill(theme::accent());
            if ui.add_enabled(ready, b.min_size(vec2(92.0, 28.0))).clicked() {
                out = Some(true);
            }
            if ui.add(Button::new("Cancel").min_size(vec2(92.0, 28.0))).clicked() {
                out = Some(false);
            }
        });
        out
    }
    fn name(&mut self, ui: &mut Ui) -> bool {
        let field = TextEdit::singleline(&mut self.text).desired_width(f32::INFINITY);
        let r = ui.add(field.margin(Margin::symmetric(8, 6)));
        r.named(Role::TextInput, "New name");
        if std::mem::take(&mut self.fresh) {
            r.request_focus();
        }
        if r.changed() {
            self.error.clear();
            self.typed = Some(Instant::now());
        }
        let t = match self.kind {
            "scene" => "Small letters, digits and _. Its folder and its script come along",
            "file" | "folder" => "With a / it goes into a folder: old/notes",
            _ if self.nested => "Letters, digits, _ and -. With a / it goes into a folder: walls/gate",
            _ => "Letters, digits, _ and -",
        };
        ui.label(RichText::new(t).size(11.5).color(theme::weak()));
        r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
    }
    fn instead(&mut self, ui: &mut Ui) {
        if self.others.is_empty() {
            return;
        }
        ui.horizontal(|ui| {
            ui.label("Use instead");
            let shown = if self.instead.is_empty() { "nothing" } else { &self.instead };
            let b = ComboBox::from_id_salt("use instead").width(ui.available_width() - 14.0).selected_text(shown);
            let mut new = None;
            let list = b.icon(widgets::caret).height(360.0).show_ui(ui, |ui| {
                ScrollArea::vertical().max_height(340.0).show_rows(
                    ui,
                    theme::ROW,
                    self.others.len() + 1,
                    |ui, range| {
                        for nr in range {
                            let name = if nr == 0 { "" } else { &self.others[nr - 1] };
                            let word = if nr == 0 { "nothing" } else { name };
                            if ui.selectable_label(name == self.instead, word).clicked() {
                                new = Some(name.to_string());
                            }
                        }
                    },
                );
            });
            list.response.named(Role::ComboBox, "Use instead");
            if let Some(name) = new {
                (self.instead, self.error) = (name, String::new());
            }
        });
    }
    fn places(&mut self, ui: &mut Ui) {
        let all = self.plan.places.len();
        let sure = self.plan.sure().count();
        if all == 0 {
            if self.plan.refusals.is_empty() {
                note(ui, theme::weak(), "Nothing else in the game names it");
            }
            return;
        }
        let change = self.way != Way::Delete || !self.instead.is_empty();
        let (places, ticks) = (&mut self.plan.places, &mut self.ticks);
        Frame::new().fill(theme::well()).corner_radius(8).inner_margin(Margin::same(8)).show(ui, |ui| {
            ScrollArea::vertical().max_height(260.0).auto_shrink([false, true]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                for (is_sure, count) in [(true, sure), (false, all - sure)] {
                    if count == 0 {
                        continue;
                    }
                    let some = if count == 1 { "1 place".to_string() } else { format!("{count} places") };
                    let t = match (is_sure, change) {
                        (true, true) => format!("Changes with it: {some}"),
                        (true, false) => format!("Will name something that is gone: {some}"),
                        (false, true) => "The same word, it may mean something else. Tick what shall change".into(),
                        (false, false) => "The same word, it may mean something else".into(),
                    };
                    ui.label(strong(t).size(12.0).color(theme::bright()));
                    let own = places.iter_mut().enumerate().filter(|p| p.1.found.sure == is_sure);
                    for (nr, p) in own.take(SHOWN) {
                        let before = p.on;
                        place(ui, &p.found, &mut p.on, change);
                        if p.on != before {
                            ticks.insert(nr, p.on);
                        }
                    }
                    if count > SHOWN {
                        note(ui, theme::weak(), &format!("and {} more", count - SHOWN));
                    }
                    ui.add_space(4.0);
                }
            });
        });
        ui.add_space(4.0);
    }
    fn remarks(&self, ui: &mut Ui) {
        let along: Vec<&str> =
            self.plan.moves.iter().map(|m| m.0.as_str()).filter(|m| !self.files.iter().any(|f| f == m)).collect();
        if !along.is_empty() {
            note(ui, theme::weak(), &format!("Goes with it: {}", few(&along)));
        }
        if !self.plan.guesses.is_empty() {
            let t = "A script puts names together here and may mean it. That is not changed, look at it yourself:";
            note(ui, theme::warn(), t);
            for g in self.plan.guesses.iter().take(FEW) {
                note(ui, theme::weak(), &format!("{}:{}  {}", g.file, g.line, g.text));
            }
            if self.plan.guesses.len() > FEW {
                note(ui, theme::weak(), &format!("and {} more", self.plan.guesses.len() - FEW));
            }
        }
        for t in self.plan.notes.iter().take(FEW) {
            note(ui, theme::warn(), t);
        }
        if !self.plan.unread.is_empty() {
            let all: Vec<&str> = self.plan.unread.iter().map(String::as_str).collect();
            note(ui, theme::warn(), &format!("Cannot be read right now, look at it yourself: {}", few(&all)));
        }
    }
}
fn few(all: &[&str]) -> String {
    let more = all.len().saturating_sub(FEW);
    let shown = all[..all.len() - more].join(", ");
    if more == 0 { shown } else { format!("{shown} and {more} more") }
}
