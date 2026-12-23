//! Menüs aus der Liste der Befehle.
use crate::{
    action::{self, Action},
    editor::Cx,
    panel::PANELS,
    theme::{self, icons},
};
use egui::{Button, RichText, Ui};

const MENUS: &[&str] = &["File", "Edit", "Create", "View", "Play", "Window", "Help"];

pub fn bar(ui: &mut Ui, cx: &mut Cx) {
    for name in MENUS {
        let own = |a: &&&'static Action| a.menu.split('/').next() == Some(name);
        let list: Vec<&'static Action> = action::all().iter().filter(own).copied().collect();
        if list.is_empty() && *name != "Window" {
            continue;
        }
        ui.menu_button(*name, |ui| {
            ui.set_min_width(230.0);
            items(ui, cx, name, &list);
            if *name == "Window" {
                ui.separator();
                for p in PANELS {
                    if ui.add(Button::new(format!("{}   {}", p.icon, p.title))).on_hover_text(p.help).clicked() {
                        cx.ed.show.push(p.id.into());
                        ui.close();
                    }
                }
            }
        });
    }
}
fn items(ui: &mut Ui, cx: &mut Cx, at: &str, list: &[&'static Action]) {
    let mut done: Vec<&str> = vec![];
    for a in list {
        if a.menu == at {
            if a.gap && !ui.min_rect().is_negative() {
                ui.separator();
            }
            item(ui, cx, a);
            match a.id {
                "project.open" => crate::projects::menu::recent(ui, cx),
                "project.close" => drop(ui.separator()),
                _ => {}
            }
            continue;
        }
        // Untermenü an der Stelle seines ersten Eintrags
        let sub = &a.menu[..at.len() + 1 + a.menu[at.len() + 1..].find('/').unwrap_or(a.menu.len() - at.len() - 1)];
        if done.contains(&sub) {
            continue;
        }
        done.push(sub);
        let inner: Vec<_> = list.iter().filter(|b| b.menu.starts_with(sub)).copied().collect();
        ui.menu_button(format!("{}   {}", icons::DOTS_THREE, &sub[at.len() + 1..]), |ui| items(ui, cx, sub, &inner));
    }
}
/// Ein Befehl als Zeile mit Symbol und Taste
pub fn item(ui: &mut Ui, cx: &mut Cx, a: &'static Action) {
    let icon = match a.checked.map(|c| c(cx)) {
        Some(true) => icons::CHECK,
        _ if a.icon.is_empty() => " ",
        _ => a.icon,
    };
    let keys = RichText::new(cx.ed.keys.text(a)).size(11.0).color(theme::FAINT);
    let on = (a.on)(cx);
    let b = Button::new((RichText::new(icon).size(14.0).color(theme::WEAK), a.title)).right_text(keys);
    if ui.add_enabled(on, b.min_size(egui::vec2(ui.available_width(), 0.0))).clicked() {
        cx.ed.run(a.id);
        ui.close();
    }
}
