mod window;

pub use window::{Window, ui};

use crate::{
    asset::{Asset, AssetKind},
    editor::{Ask, Cx},
    theme::icons,
    toast::Tone,
};
use egui::Ui;
use skald_edit::Named;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    Rename,
    Copy,
    Delete,
}
#[derive(Default)]
pub struct Naming {
    pub window: Option<Window>,
    done: Vec<Done>,
}
struct Done {
    step: u64,
    what: Named,
    way: Way,
    from: String,
    to: String,
}

pub fn open(cx: &mut Cx, what: Named, name: &str, way: Way) {
    if cx.ed.play.on() {
        return cx.ed.toasts.add(Tone::Info, "Stop playing first");
    }
    let all = cx.ed.docs.p.named(what);
    if !all.iter().any(|n| n == name) {
        let t = format!("The {} {name} does not belong to this game, its files are not changed here", what.title());
        return cx.ed.toasts.add(Tone::Bad, t);
    }
    cx.ed.naming.window = Some(Window::new(cx, what, name, way, all));
}
pub fn menu(ui: &mut Ui, cx: &mut Cx, what: Named, name: &str) {
    let move_too = if what == Named::Scene { "Rename …" } else { "Rename or move …" };
    let rows = [
        (Way::Rename, icons::TEXTBOX, move_too),
        (Way::Copy, icons::COPY_SIMPLE, "Make a copy …"),
        (Way::Delete, icons::TRASH, "Delete …"),
    ];
    for (way, icon, text) in rows {
        let b = egui::Button::new(format!("{icon}   {text}"));
        if ui.add_enabled(!cx.ed.play.on(), b).clicked() {
            open(cx, what, name, way);
            ui.close();
        }
    }
}
pub fn of(a: &Asset) -> Option<Named> {
    match a.kind {
        AssetKind::Material => Some(Named::Material),
        AssetKind::Prefab => Some(Named::Prefab),
        _ => None,
    }
}
pub fn turn(cx: &mut Cx, forward: bool, n: usize) -> Option<String> {
    let clean = !cx.ed.docs.p.is_dirty();
    let (mut last, mut named) = (None, false);
    for _ in 0..n {
        let p = &mut cx.ed.docs.p;
        let was = p.step_id();
        let label = if forward { p.redo() } else { p.undo() };
        if label.is_none() {
            break;
        }
        let nr = if forward { p.step_id() } else { was };
        last = label;
        let Some(d) = cx.ed.naming.done.iter().find(|d| d.step == nr) else { continue };
        named = true;
        let (what, way, mut from, mut to) = (d.what, d.way, d.from.clone(), d.to.clone());
        if !forward {
            std::mem::swap(&mut from, &mut to);
        }
        if way == Way::Rename {
            follow(cx, what, &from, &to);
        }
        stay(cx, &[&to, &from]);
    }
    if named && clean {
        cx.ed.save();
    }
    if named {
        cx.ed.library.again();
    }
    last
}
fn follow(cx: &mut Cx, what: Named, from: &str, to: &str) {
    match what {
        Named::Scene => {
            cx.ed.tabs.renamed(from, to);
            cx.ed.look.renamed(from, to);
            follow(cx, Named::Script, from, to);
            if cx.ed.docs.scene == from {
                show(cx, to);
            }
        }
        Named::Script => {
            let file = |n: &str| format!("scripts/{n}.luau");
            if !cx.ed.docs.p.has(&file(from)) {
                cx.ed.code.renamed(&file(from), &file(to));
            }
        }
        Named::Material if cx.ed.material.name == from => cx.ed.material.name = to.into(),
        Named::Prefab => {
            let file = Named::Prefab.file(from);
            if cx.ed.docs.inside.as_ref().is_some_and(|i| Some(&i.file) == file.as_ref()) {
                crate::inside::leave(cx);
            }
        }
        _ => {}
    }
}
fn stay(cx: &mut Cx, next: &[&str]) {
    let all = cx.ed.docs.p.named(Named::Scene);
    let brought = cx.ed.docs.p.packs.examples();
    let there = |s: &str| all.iter().chain(&brought).any(|a| a == s);
    cx.ed.tabs.open.retain(|s| there(s));
    cx.ed.store_tabs();
    if there(&cx.ed.docs.scene) {
        return;
    }
    let mut next = next.iter().map(|s| s.to_string()).chain(cx.ed.tabs.open.clone()).chain(all.clone());
    if let Some(s) = next.find(|s| there(s)) {
        show(cx, &s);
    }
}
fn show(cx: &mut Cx, scene: &str) {
    match cx.ed.docs.open(scene) {
        Ok(()) => cx.ed.ask(Ask::Scene(scene.into())),
        Err(e) => cx.ed.toasts.add(Tone::Bad, format!("{e:#}")),
    }
}
