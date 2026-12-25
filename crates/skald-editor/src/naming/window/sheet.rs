//! Was in dem Fenster steht.
use super::{Way, Window};
use crate::theme::{self, icons, strong, widgets};
use egui::{
    Align, Button, Checkbox, Color32, ComboBox, Frame, Key, Label, Layout, Margin, RichText, ScrollArea, TextEdit, Ui,
    vec2,
};
use skald_edit::{Named, Use};

/// So viele Stellen stehen in der Liste. Mitgeändert werden alle
const SHOWN: usize = 200;

impl Window {
    fn takes_part(&self) -> bool {
        self.way == Way::Rename || !self.instead.is_empty()
    }
    /// Rückgabe: bestätigt oder abgebrochen
    pub(super) fn sheet(&mut self, ui: &mut Ui) -> Option<bool> {
        let verb = match self.way {
            Way::Rename => "Rename",
            Way::Copy => "Copy",
            Way::Delete => "Delete",
        };
        let title = format!("{verb} the {} {}", self.what.title(), self.name);
        ui.add(Label::new(strong(title).size(15.0).color(theme::BRIGHT)).truncate());
        ui.add_space(6.0);
        let enter = match self.way {
            Way::Delete => self.instead(ui),
            _ => self.name(ui),
        };
        if self.way == Way::Rename && self.what == Named::Material {
            self.file(ui);
        }
        ui.add_space(6.0);
        if self.way != Way::Copy {
            self.places(ui);
        }
        let shared = self.models.iter().filter(|m| !m.1).count();
        if shared > 0 {
            let t = format!(
                "{shared} shared models carry this name too, for example {}. If one of them stands in the game, it \
                 keeps asking for it",
                self.models.iter().find(|m| !m.1).map_or("", |m| m.0.as_str())
            );
            note(ui, theme::WARN, &t);
        }
        if !self.uses.unread.is_empty() {
            let t = format!("Cannot be read right now, look at it yourself: {}", self.uses.unread.join(", "));
            note(ui, theme::WARN, &t);
        }
        let wrong = self.wrong();
        if let Some(t) = wrong.as_deref().or(Some(self.error.as_str()).filter(|e| !e.is_empty())) {
            note(ui, theme::BAD, t);
        }
        note(ui, theme::FAINT, "Undo takes it back. The project is saved with it, also what was not saved before");
        ui.add_space(6.0);
        let mut out = (enter && wrong.is_none()).then_some(true);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let b = Button::new(RichText::new(verb).color(theme::ON_ACCENT)).fill(theme::ACCENT);
            if ui.add_enabled(wrong.is_none(), b.min_size(vec2(92.0, 28.0))).clicked() {
                out = Some(true);
            }
            if ui.add(Button::new("Cancel").min_size(vec2(92.0, 28.0))).clicked() {
                out = Some(false);
            }
        });
        out
    }
    /// Rückgabe: mit der Eingabetaste bestätigt
    fn name(&mut self, ui: &mut Ui) -> bool {
        let field = TextEdit::singleline(&mut self.text).desired_width(f32::INFINITY);
        let r = ui.add(field.margin(Margin::symmetric(8, 6)));
        crate::named::Named::named(&r, egui::Role::TextInput, "New name");
        if std::mem::take(&mut self.fresh) {
            r.request_focus();
        }
        if r.changed() {
            self.error.clear();
        }
        let t = match self.what {
            Named::Scene => "Small letters, digits and _. Its folder and its script come along",
            Named::Material => "Letters, digits, _ and -",
            Named::Script | Named::Prefab => "Letters, digits, _ and -. With a / it goes into a folder: walls/gate",
        };
        ui.label(RichText::new(t).size(11.5).color(theme::WEAK));
        r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
    }
    fn file(&mut self, ui: &mut Ui) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label("Stands in");
            let w = ui.available_width() - 34.0;
            ui.add(TextEdit::singleline(&mut self.file).desired_width(w).margin(Margin::symmetric(8, 4)));
            let menu = ui.menu_button(icons::CARET_DOWN, |ui| {
                for f in &self.files {
                    if ui.button(f.as_str()).clicked() {
                        self.file = f.clone();
                        ui.close();
                    }
                }
            });
            crate::named::Named::named(&menu.response, egui::Role::Button, "Files with materials");
        });
        note(ui, theme::WEAK, "materials.toml, or a file of your own like materials/walls.toml");
    }
    fn instead(&mut self, ui: &mut Ui) -> bool {
        ui.horizontal(|ui| {
            ui.label("Use instead");
            let shown = if self.instead.is_empty() { "nothing" } else { &self.instead };
            let b = ComboBox::from_id_salt("instead").width(ui.available_width() - 14.0).selected_text(shown);
            let mut new = None;
            let list = b.icon(widgets::caret).height(360.0).show_ui(ui, |ui| {
                for n in std::iter::once("").chain(self.others.iter().map(String::as_str)) {
                    let word = if n.is_empty() { "nothing" } else { n };
                    if ui.selectable_label(n == self.instead, word).clicked() {
                        new = Some(n.to_string());
                    }
                }
            });
            crate::named::Named::named(&list.response, egui::Role::ComboBox, "Use instead");
            if let Some(n) = new {
                (self.instead, self.error) = (n, String::new());
            }
        });
        false
    }
    /// Alle Stellen: erst die eindeutigen, dann die mit demselben Wort
    fn places(&mut self, ui: &mut Ui) {
        let n = self.uses.sure().count();
        let rest = self.uses.all.len() - n;
        if n + rest == 0 {
            return note(ui, theme::WEAK, "Nothing else in the game names it");
        }
        let change = self.takes_part();
        let (uses, picked) = (&self.uses.all, &mut self.picked);
        Frame::new().fill(theme::WELL).corner_radius(5).inner_margin(Margin::same(8)).show(ui, |ui| {
            ScrollArea::vertical().max_height(260.0).auto_shrink([false, true]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                let one = |n: usize| if n == 1 { "1 place".to_string() } else { format!("{n} places") };
                for sure in [true, false] {
                    let count = if sure { n } else { rest };
                    if count == 0 {
                        continue;
                    }
                    let t = match (sure, change) {
                        (true, true) => format!("Changes with it: {}", one(count)),
                        (true, false) => format!("Will name something that is gone: {}", one(count)),
                        (false, true) => "The same word, it may mean something else. Tick what shall change".into(),
                        (false, false) => "The same word, it may mean something else".into(),
                    };
                    ui.label(strong(t).size(12.0).color(theme::BRIGHT));
                    let own = uses.iter().zip(picked.iter_mut()).filter(|u| u.0.sure == sure);
                    for (u, on) in own.take(SHOWN) {
                        place(ui, u, on, change);
                    }
                    if count > SHOWN {
                        note(ui, theme::WEAK, &format!("and {} more", count - SHOWN));
                    }
                    ui.add_space(4.0);
                }
            });
        });
        ui.add_space(4.0);
    }
}
/// Eine Stelle: Datei und Zeile, dann der Text
pub(crate) fn place(ui: &mut Ui, u: &Use, on: &mut bool, change: bool) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        if change {
            let r = ui.add(Checkbox::without_text(on));
            crate::named::Named::named(&r, egui::Role::CheckBox, &format!("{}:{}", u.file, u.line));
        }
        let at = RichText::new(format!("{}:{}", u.file, u.line)).size(11.5).color(theme::LINK);
        ui.label(at);
        let text = RichText::new(&u.text).monospace().size(11.0).color(theme::WEAK);
        ui.add(Label::new(text).truncate());
    });
}
pub(crate) fn note(ui: &mut Ui, ink: Color32, t: &str) {
    ui.add(Label::new(RichText::new(t).size(11.5).color(ink)).wrap());
}
