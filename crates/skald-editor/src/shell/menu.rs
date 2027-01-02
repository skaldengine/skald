use super::{dock, layout};
use crate::{
    action::Action,
    buttons::{Target, targets},
    editor::Cx,
    inspector::{
        names,
        objects::{is_usual, order},
    },
    named::Named,
    theme::{self, icons},
};
use egui::{Atom, AtomExt as _, Button, RichText, ScrollArea, Ui, vec2};

const MENUS: &[&str] = &["File", "Edit", "Object", "Game", "View", "Window", "Help"];
const WIDE: f32 = 300.0;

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
pub fn add(ui: &mut Ui, cx: &mut Cx) {
    let b = ui.menu_button(format!("{} Add", icons::PLUS), |ui| {
        ui.set_width(WIDE);
        let mut list: Vec<(String, Target)> = targets().map(|t| (t.menu().into_owned(), t)).collect();
        list.retain(|(m, t)| m.split('/').next() == Some("Object") && t.rank() < 2);
        list.sort_by_key(|(_, t)| t.rank());
        items(ui, cx, "Object", &list);
    });
    b.response.named(egui::Role::Button, "Add to the scene");
    b.response.on_hover_text("Add something to the scene");
}
fn menu(ui: &mut Ui, cx: &mut Cx, name: &str) {
    let high = (ui.ctx().content_rect().height() - 64.0).max(120.0);
    ui.set_width(if name == "Window" { dock::ROOM } else { WIDE });
    ui.set_max_height(high);
    let own = targets().map(|t| (t.menu().into_owned(), t));
    let mut list: Vec<(String, Target)> = own.filter(|(m, _)| m.split('/').next() == Some(name)).collect();
    if name == "Object" {
        list.sort_by_key(|(_, t)| t.rank());
    }
    ScrollArea::vertical().max_height(high).show(ui, |ui| {
        items(ui, cx, name, &list);
        match name {
            "Object" => components(ui, cx, high),
            "Window" => windows(ui, cx),
            _ => {}
        }
    });
}
fn items(ui: &mut Ui, cx: &mut Cx, at: &str, list: &[(String, Target)]) {
    let mut done: Vec<&str> = vec![];
    for (nr, (menu, t)) in list.iter().enumerate() {
        if menu == at {
            if t.has_gap() && nr > 0 {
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
        ui.menu_button((sign(icons::DOTS_THREE), &sub[from..]), |ui| {
            ui.set_max_width(WIDE);
            items(ui, cx, sub, &inner);
        });
    }
}
fn windows(ui: &mut Ui, cx: &mut Cx) {
    ui.menu_button((sign(icons::LAYOUT), "Layouts"), |ui| layout::menu::list(ui, cx));
    ui.separator();
    if let Some(id) = dock::grid(ui, cx, "") {
        cx.ed.bring(&[id]);
        ui.close();
    }
}
fn components(ui: &mut Ui, cx: &mut Cx, high: f32) {
    ui.separator();
    let ready = cx.ed.select.primary().is_some_and(|i| crate::edits::objects::is_object(&cx.ed.docs.p, i));
    let inner = ui.add_enabled_ui(ready, |ui| {
        ui.menu_button((sign(icons::PUZZLE_PIECE), "Component"), |ui| {
            ui.set_width(WIDE);
            ScrollArea::vertical().max_height(high).show(ui, |ui| list(ui, cx));
        })
    });
    inner.inner.response.on_disabled_hover_text("Select an object first");
}
fn list(ui: &mut Ui, cx: &mut Cx) {
    let (known, flat) = (&cx.ed.docs.p.components, cx.ed.look.flat);
    let usual = known.iter().filter(|c| is_usual(&c.name, flat));
    let mut all: Vec<_> = usual.map(|c| (names::plain(&c.name), known.word(c), c.help.clone())).collect();
    all.sort_by_cached_key(|(title, name, _)| (order::rank(name), title.clone()));
    for (title, name, help) in all {
        if entry(ui, order::icon(&name), &title, "").on_hover_text(help).clicked() {
            cx.ed.bring(&["inspector"]);
            crate::inspector::objects::ask_for(ui.ctx(), name);
            ui.close();
        }
    }
}
pub fn sign(icon: &str) -> Atom<'static> {
    RichText::new(icon).size(14.0).color(theme::weak()).atom_size(vec2(17.0, 16.0))
}
pub fn entry(ui: &mut Ui, icon: &str, text: &str, keys: &str) -> egui::Response {
    let keys = RichText::new(keys).size(11.0).color(theme::faint());
    ui.add(Button::new((sign(icon), text)).right_text(keys).min_size(vec2(ui.available_width(), 0.0)))
}
pub fn item(ui: &mut Ui, cx: &mut Cx, a: &'static Action) {
    line(ui, cx, Target::Action(a));
}
fn line(ui: &mut Ui, cx: &mut Cx, t: Target) {
    let icon = match t.is_checked(cx) {
        Some(true) => icons::CHECK,
        _ => t.icon(),
    };
    let (keys, ready) = (cx.ed.keys.text_of(t.id()), t.is_ready(cx));
    if ui.add_enabled_ui(ready, |ui| entry(ui, icon, t.title(), &keys)).inner.clicked() {
        cx.ed.run(t.id());
        ui.close();
    }
}
