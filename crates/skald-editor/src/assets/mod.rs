mod order;
mod tiles;
mod work;

pub use order::{Order, PAGE};
pub use work::{Assets, Hit, Told, step};

use crate::{
    editor::Cx,
    panel::{Home, Panel, PanelInfo},
    projects::settings::{choice, head, note},
    theme::{self, icons, widgets},
};
use egui::{Button, Label, OpenUrl, RichText, ScrollArea, Ui};
use order::{KINDS, MOST, SIZES};
use std::mem::take;

pub const PANEL: PanelInfo = PanelInfo {
    id: "assets",
    title: "Free assets",
    icon: icons::DOWNLOAD_SIMPLE,
    help: "Find models, surfaces and skies that are free for every use, and take them into the game",
    home: Home::Hidden,
    actions: &[],
    make: || Box::new(Window),
};

struct Window;
impl Panel for Window {
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let mut all = take(&mut cx.ed.projects.assets);
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| all.ui(ui, cx));
        cx.ed.projects.assets = all;
    }
}

impl Assets {
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        head(ui, "Models, surfaces and skies");
        ui.horizontal_wrapped(|ui| {
            note(ui, theme::weak(), "Free for every use, also in games that are sold.");
            if ui.link(RichText::new("From Poly Haven").size(11.5)).clicked() {
                ui.ctx().open_url(OpenUrl::new_tab("https://polyhaven.com"));
            }
        });
        self.ask(ui);
        self.status(ui, cx);
        self.results(ui);
    }
    fn ask(&mut self, ui: &mut Ui) {
        ui.add_space(4.0);
        let mut go = widgets::line(ui, "What do you need? In English", &mut self.words, "old chair");
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            for (kind, title) in KINDS {
                if ui.selectable_label(self.kind == kind, title).clicked() {
                    go |= self.kind != kind && self.found.is_some();
                    self.kind = kind;
                }
            }
        });
        let help = "Edge of the pictures: 1k loads quickly, 4k is for what stands right before the camera";
        if let Some(size) = choice(ui, "Pictures", help, &SIZES, self.size) {
            self.size = size;
        }
        ui.add_space(2.0);
        go |= ui.button(format!("{}  Search", icons::MAGNIFYING_GLASS)).clicked();
        if go {
            self.chosen.clear();
            self.seek(PAGE);
        }
    }
    fn status(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if let Some(doing) = self.doing() {
            ui.add_space(6.0);
            waits(ui, &doing);
            if ui.button("Stop").clicked() {
                self.stop();
            }
        }
        let Some(last) = self.last.take() else { return };
        let (icon, ink) =
            if last.good { (icons::CHECK_CIRCLE, theme::good()) } else { (icons::X_CIRCLE, theme::bad()) };
        ui.add_space(6.0);
        ui.add(Label::new(RichText::new(format!("{icon}  {}", last.text)).color(ink)).wrap());
        if last.good {
            let (text, panel) = match last.kind.as_str() {
                "sky" => ("Hang it up: Environment, Sky", "environment"),
                "surface" => ("Look at the material", "material"),
                _ => ("Look at the files", "library"),
            };
            if ui.link(text).clicked() {
                cx.ed.bring(&[panel]);
            }
        }
        if let Some(Order::Add { name: Some(name), .. }) = &last.other
            && ui.button(format!("Take it as {name}")).clicked()
            && let Some(other) = last.other
        {
            return self.take(other);
        }
        self.last = Some(last);
    }
    fn results(&mut self, ui: &mut Ui) {
        if self.is_searching() {
            ui.add_space(6.0);
            waits(ui, "Searching …");
        }
        if let Some(why) = &self.wrong {
            ui.add_space(6.0);
            ui.add(Label::new(RichText::new(why).color(theme::bad())).wrap());
        }
        let Some(told) = self.found.take() else {
            if self.wrong.is_none() && !self.is_searching() {
                ui.add_space(6.0);
                let text = "Search without a word to see what is loaded most. Skald asks polyhaven.com only when you \
                            search or take something, and says nothing about you or your game.";
                note(ui, theme::weak(), text);
            }
            return;
        };
        ui.add_space(8.0);
        for w in &told.warnings {
            note(ui, theme::warn(), w);
        }
        self.tiles(ui, &told.found);
        let shown = told.found.len();
        if told.more > 0 && shown < MOST {
            if ui.add_enabled(!self.is_searching(), Button::new("Show more")).clicked() {
                self.seek((shown + PAGE).min(MOST));
            }
        } else if told.more > 0 {
            note(ui, theme::weak(), &format!("{} more. Another word finds them", told.more));
        }
        if self.found.is_none() {
            self.found = Some(told);
        }
    }
}
fn waits(ui: &mut Ui, text: &str) {
    ui.horizontal(|ui| {
        ui.spinner();
        ui.add(Label::new(text).truncate());
    });
}
