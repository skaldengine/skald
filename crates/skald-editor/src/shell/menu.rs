use super::layout;
use crate::{
    action::Action,
    buttons::{Target, targets},
    editor::Cx,
    inspector::{names, objects::order},
    named::Named,
    panel::{Home, PANELS, PanelInfo},
    theme::{self, icons},
};
use egui::{Button, RichText, ScrollArea, Ui};

const MENUS: &[&str] = &["File", "Edit", "Object", "Component", "View", "Tools", "Window", "Help"];

pub fn bar(ui: &mut Ui, cx: &mut Cx) {
    for name in MENUS {
        ui.menu_button(*name, |ui| menu(ui, cx, name));
    }
}
pub fn one(ui: &mut Ui, cx: &mut Cx) {
    let b = ui.menu_button(RichText::new(icons::LIST).size(15.0), |ui| {
        for name in MENUS {
            ui.menu_button(*name, |ui| menu(ui, cx, name));
        }
    });
    b.response.named(egui::Role::Button, "Menu");
}
fn menu(ui: &mut Ui, cx: &mut Cx, name: &str) {
    let high = (ui.ctx().content_rect().height() - 64.0).max(120.0);
    ui.set_width(300.0);
    ui.set_max_height(high);
    let own = targets().map(|t| (t.menu().into_owned(), t));
    let mut list: Vec<(String, Target)> = own.filter(|(m, _)| m.split('/').next() == Some(name)).collect();
    if name == "Object" {
        list.sort_by_key(|(_, t)| t.rank());
    }
    ScrollArea::vertical().max_height(high).show(ui, |ui| {
        items(ui, cx, name, &list);
        match name {
            "Component" => components(ui, cx),
            "Window" => windows(ui, cx),
            _ => {}
        }
    });
}
fn items(ui: &mut Ui, cx: &mut Cx, at: &str, list: &[(String, Target)]) {
    let mut done: Vec<&str> = vec![];
    for (menu, t) in list {
        if menu == at {
            if t.has_gap() && !ui.min_rect().is_negative() {
                ui.separator();
            }
            line(ui, cx, *t);
            match t.id() {
                "project.open" => crate::projects::menu::recent(ui, cx),
                "project.close" => drop(ui.separator()),
                _ => {}
            }
            continue;
        }
        let from = at.len() + 1;
        let sub = &menu[..from + menu[from..].find('/').unwrap_or(menu.len() - from)];
        if done.contains(&sub) {
            continue;
        }
        done.push(sub);
        let inside = |m: &str| m.strip_prefix(sub).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
        let inner: Vec<_> = list.iter().filter(|(m, _)| inside(m)).cloned().collect();
        ui.menu_button(format!("{}   {}", icons::DOTS_THREE, &sub[from..]), |ui| {
            ui.set_max_width(300.0);
            items(ui, cx, sub, &inner);
        });
    }
}
fn windows(ui: &mut Ui, cx: &mut Cx) {
    ui.menu_button(format!("{}   Layouts", icons::LAYOUT), |ui| layout::menu::list(ui, cx));
    ui.separator();
    let first = |p: &&&PanelInfo| p.home != Home::Hidden;
    for p in PANELS.iter().filter(first).chain(PANELS.iter().filter(|p| !first(p))) {
        if ui.add(Button::new(format!("{}   {}", p.icon, p.title))).on_hover_text(p.help).clicked() {
            cx.ed.bring(&[p.id]);
            ui.close();
        }
    }
}
fn components(ui: &mut Ui, cx: &mut Cx) {
    let ready = cx.ed.select.primary().is_some_and(|i| crate::edits::objects::is_object(&cx.ed.docs.p, i));
    let known = &cx.ed.docs.p.components;
    let mut all: Vec<_> = known.iter().map(|c| (names::plain(&c.name), known.word(c), c.help.clone())).collect();
    all.sort_by_cached_key(|(title, name, _)| (order::rank(name), title.clone()));
    for (title, name, help) in all {
        let icon = RichText::new(order::icon(&name)).size(14.0).color(theme::WEAK);
        let b = Button::new((icon, title)).min_size(egui::vec2(ui.available_width(), 0.0));
        let b = ui.add_enabled(ready, b).on_hover_text(help);
        if b.on_disabled_hover_text("Select an object first").clicked() {
            cx.ed.bring(&["inspector"]);
            crate::inspector::objects::ask_for(ui.ctx(), name);
            ui.close();
        }
    }
}
pub fn item(ui: &mut Ui, cx: &mut Cx, a: &'static Action) {
    line(ui, cx, Target::Action(a));
}
fn line(ui: &mut Ui, cx: &mut Cx, t: Target) {
    let icon = match t.is_checked(cx) {
        Some(true) => icons::CHECK,
        _ if t.icon().is_empty() => " ",
        _ => t.icon(),
    };
    let keys = RichText::new(cx.ed.keys.text_of(t.id())).size(11.0).color(theme::FAINT);
    let ready = t.is_ready(cx);
    let b = Button::new((RichText::new(icon).size(14.0).color(theme::WEAK), t.title())).right_text(keys);
    if ui.add_enabled(ready, b.min_size(egui::vec2(ui.available_width(), 0.0))).clicked() {
        cx.ed.run(t.id());
        ui.close();
    }
}
