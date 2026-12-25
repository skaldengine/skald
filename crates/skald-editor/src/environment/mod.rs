//! Licht, Wetter und Bild der Szene. Alles wirkt sofort.
mod lamps;
mod sun;

use crate::{
    editor::Cx,
    inspector::{form, schema, table},
    panel::{Home, Panel, PanelInfo},
    theme::{self, icons, widgets},
};
use egui::{Button, RichText, ScrollArea, Ui};
use skald_edit::{Kind, json};

pub const PANEL: PanelInfo = PanelInfo {
    id: "environment",
    title: "Environment",
    icon: icons::SUN_HORIZON,
    help: "Sun, sky, fog, weather and exposure of the scene",
    home: Home::Right,
    actions: &[],
    make: || Box::new(Environment::default()),
};
#[derive(Default)]
struct Environment {
    filter: String,
    lamps: lamps::Lamps,
}
impl Panel for Environment {
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let Some(env) = table(&cx.ed.docs, "env") else {
            self.lamps.ui(ui, cx);
            ui.add_space(6.0);
            ui.label(RichText::new("This scene has no light of its own yet, it uses the defaults.").color(theme::WEAK));
            if ui.add(Button::new(format!("{}   Set light and weather here", icons::PLUS))).clicked() {
                let main = cx.ed.docs.main();
                cx.ed.edit("Add light and weather", |p| p.add_table(&main, "env", false, json!({})));
            }
            return;
        };
        if let Some(t) = cx.ed.sought("environment") {
            self.filter = t;
        }
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            sun::ui(ui, cx, env);
            ui.add_space(6.0);
            self.lamps.ui(ui, cx);
            ui.add_space(6.0);
            widgets::search(ui, &mut self.filter, "Filter the fields");
            ui.add_space(4.0);
            form::show(ui, cx, &[env], schema::fields(Kind::Table, "env"), &self.filter);
        });
    }
}
