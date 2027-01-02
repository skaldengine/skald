use super::{
    Files,
    cards::{Spot, last, parent},
    carry,
    side::TOP,
};
use crate::{
    editor::Cx,
    named::Named,
    theme::{self, icons, widgets},
};
use egui::{
    Align, Button, Frame, Label, Layout, Margin, PopupCloseBehavior, RichText, Role, Slider, Ui,
    containers::menu::{MenuButton, MenuConfig},
};

impl Files {
    pub(super) fn head(&mut self, ui: &mut Ui, cx: &mut Cx, slim: bool) {
        Frame::new().inner_margin(Margin { left: 8, right: 8, top: 6, bottom: 4 }).show(ui, |ui| {
            if slim {
                widgets::search(ui, &mut self.search, "Search the files");
            }
            ui.horizontal(|ui| {
                if slim {
                    self.places(ui, cx);
                } else {
                    ui.scope(|ui| {
                        ui.set_width((ui.available_width() - 190.0).clamp(80.0, 420.0));
                        widgets::search(ui, &mut self.search, "Search the files");
                    });
                }
                self.keep(ui);
                new(ui, cx);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().slider_width = 84.0;
                    let s = Slider::new(&mut self.size, 64.0..=180.0).show_value(false);
                    ui.add(s).on_hover_text("Size of the pictures");
                    ui.label(RichText::new(icons::IMAGE).size(12.0).color(theme::faint()));
                });
            });
        });
    }
    fn places(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let (icon, text) = match &self.spot {
            Spot::All => (icons::SQUARES_FOUR, "Everything".to_string()),
            Spot::Kind(kind) => (kind.icon(), kind.title().to_string()),
            Spot::Folder(_) => (icons::FOLDER_OPEN, "Folders".to_string()),
            Spot::Pack(name) => (icons::PACKAGE, name.clone()),
        };
        let before = self.spot.clone();
        let stay = MenuConfig::new().close_behavior(PopupCloseBehavior::CloseOnClickOutside);
        let title = RichText::new(format!("{icon}  {text}  {}", icons::CARET_DOWN)).size(12.0);
        let (button, _) = MenuButton::new(title).config(stay).ui(ui, |ui| {
            ui.set_width(240.0);
            ui.set_height(340.0);
            self.side(ui, cx);
            if self.spot != before && !matches!(self.spot, Spot::Folder(_)) {
                ui.close();
            }
        });
        button.named(Role::Button, "Kinds and folders").holds(&text);
        button.on_hover_text("Kinds and folders of the files");
    }
    fn keep(&mut self, ui: &mut Ui) {
        let text = self.search.trim().to_string();
        if text.is_empty() {
            return;
        }
        let at = self.saved.iter().position(|s| *s == text);
        let tip = if at.is_some() { "Forget this search" } else { "Keep this search" };
        if widgets::mini(ui, if at.is_some() { icons::STAR_HALF } else { icons::STAR }, tip).clicked() {
            match at {
                Some(nr) => drop(self.saved.remove(nr)),
                None => self.saved.push(text),
            }
        }
    }
    pub(super) fn trail(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let file = cx.ed.data.file.clone();
        let dir = match &self.spot {
            _ if !file.is_empty() => parent(&file).to_string(),
            Spot::Folder(dir) => dir.clone(),
            Spot::Pack(name) => return pack(ui, cx, name),
            _ => return,
        };
        let ends = dir.match_indices('/').map(|m| m.0).chain((!dir.is_empty()).then_some(dir.len()));
        let steps: Vec<&str> = std::iter::once("").chain(ends.map(|n| &dir[..n])).collect();
        Frame::new().inner_margin(Margin { left: 8, right: 8, top: 2, bottom: 3 }).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for step in steps {
                    let text = if step.is_empty() { TOP } else { last(step) };
                    let here = file.is_empty() && step == dir;
                    let ink = if here { theme::bright() } else { theme::weak() };
                    let r = ui.add(Button::new(RichText::new(text).size(12.0).color(ink)).frame(false));
                    if r.clicked() {
                        cx.ed.library.desk.go = Some(Spot::Folder(step.into()));
                    }
                    carry::target(ui, cx, r.rect, step);
                    if step != dir || !file.is_empty() {
                        ui.label(RichText::new(icons::CARET_RIGHT).size(9.0).color(theme::faint()));
                    }
                }
                if !file.is_empty() {
                    ui.label(RichText::new(last(&file)).size(12.0).color(theme::bright()));
                    if widgets::mini(ui, icons::X, "Back to the files").clicked() {
                        cx.ed.data.file.clear();
                    }
                }
            });
        });
    }
}
fn pack(ui: &mut Ui, cx: &Cx, name: &str) {
    let Some(p) = cx.ed.library.packs.iter().find(|p| p.name == name) else { return };
    let about = p.about.trim_end_matches('.');
    let about = if about.is_empty() { String::new() } else { format!("{about}. ") };
    Frame::new().inner_margin(Margin { left: 8, right: 8, top: 2, bottom: 3 }).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{} {}", p.name, p.version)).size(12.0).color(theme::bright()));
            let text = RichText::new(format!("{about}Read only")).size(12.0).color(theme::weak());
            ui.add(Label::new(text).truncate());
        });
    });
}
fn new(ui: &mut Ui, cx: &mut Cx) {
    let menu = ui.menu_button(icons::PLUS, |ui| {
        ui.set_min_width(180.0);
        for (id, icon, text) in [
            ("files.folder", icons::FOLDER_PLUS, "New folder …"),
            ("data.new", icons::FILE_PLUS, "New text file …"),
            ("file.scene", icons::FILM_SLATE, "New scene …"),
        ] {
            if ui.button(format!("{icon}   {text}")).clicked() {
                cx.ed.run(id);
                ui.close();
            }
        }
    });
    menu.response.named(Role::Button, "Make something new");
    menu.response.on_hover_text("Make something new");
}
