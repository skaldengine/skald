use super::named::{self, Entry, Owner, Shelf};
use crate::{
    editor::Cx,
    named::Named,
    prompt::Prompt,
    shell::{Order, menu::entry},
    theme::{self, icons},
    toast::Tone,
};
use egui::{RichText, Ui};

pub fn button(ui: &mut Ui, cx: &mut Cx) {
    let name = named::title(&cx.ed.prefs.layout);
    let b = ui.menu_button(RichText::new(icons::LAYOUT).size(16.0), |ui| list(ui, cx));
    b.response.named(egui::Role::Button, "Layout of the windows").holds(&name);
    b.response.on_hover_text("Layout of the windows");
}
pub fn list(ui: &mut Ui, cx: &mut Cx) {
    ui.set_min_width(230.0);
    let shelf = Shelf::new(&cx.ed.root, &cx.ed.game);
    let all = shelf.list();
    for (owner, title) in [(Owner::Editor, ""), (Owner::Game, "Of this game"), (Owner::Mine, "Yours")] {
        let some: Vec<&Entry> = all.iter().filter(|e| e.owner == owner).collect();
        if !some.is_empty() && !title.is_empty() {
            ui.separator();
            ui.label(RichText::new(title).size(11.0).color(theme::faint()));
        }
        for e in some {
            let icon = if cx.ed.prefs.layout == e.id { icons::CHECK } else { "" };
            if entry(ui, icon, &e.title, "").clicked() {
                cx.ed.prefs.layout_free = false;
                cx.ed.order(Order::Layout(e.id.clone()));
                ui.close();
            }
        }
    }
    ui.separator();
    let (free, hint) = ("Choose by the width of the window", "Below 1,500 points the layout for small screens");
    if entry(ui, if cx.ed.prefs.layout_free { icons::CHECK } else { "" }, free, "").on_hover_text(hint).clicked() {
        cx.ed.prefs.layout_free ^= true;
    }
    if entry(ui, icons::FLOPPY_DISK, "Save the layout …", "").clicked() {
        ask(cx, "Save the layout", "It is yours and works in every project", |cx, t| keep(cx, Owner::Mine, t));
        ui.close();
    }
    if entry(ui, icons::USERS_THREE, "Save to file …", "").clicked() {
        let hint = "In editor/layouts/ of the game, for everybody who works on it";
        ask(cx, "Save the layout with the game", hint, |cx, t| keep(cx, Owner::Game, t));
        ui.close();
    }
    let mine = all.iter().find(|e| e.owner == Owner::Mine && e.id == cx.ed.prefs.layout);
    if let Some(e) = mine
        && entry(ui, icons::TRASH, &format!("Delete '{}'", e.title), "").clicked()
    {
        match shelf.delete(&e.id) {
            Ok(()) => cx.ed.order(Order::Layout(super::DEFAULT.into())),
            Err(e) => cx.ed.toasts.add(Tone::Bad, format!("{e:#}")),
        }
        ui.close();
    }
}
fn ask(cx: &mut Cx, title: &str, hint: &str, run: fn(&mut Cx, &str)) {
    cx.ed.prompt = Some(Prompt::new(title, hint, "", run));
}
fn keep(cx: &mut Cx, owner: Owner, title: &str) {
    if !title.trim().is_empty() {
        cx.ed.order(Order::KeepLayout(owner, title.trim().into()));
    }
}
