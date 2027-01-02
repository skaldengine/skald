use super::{Entry, cards::Card, deed, packs};
use crate::{
    asset::{Asset, AssetKind},
    editor::{Ask, Cx},
    theme::{self, icons},
    toast::Tone,
    viewport,
};
use egui::{RichText, Ui};
use skald_edit::Named;

pub fn ui(ui: &mut Ui, cx: &mut Cx, c: &Card) {
    ui.set_min_width(220.0);
    let picked = cx.ed.library.desk.paths();
    if picked.len() > 1 {
        return several(ui, cx, picked);
    }
    if let Some(e) = &c.entry {
        thing(ui, cx, e);
    } else if row(ui, true, icons::ARROW_SQUARE_IN, "Open") {
        deed::open(cx, c);
    }
    if let Some(pack) = c.pack() {
        ui.separator();
        let text = format!("From the package {pack}, read only");
        ui.label(RichText::new(text).size(11.5).color(theme::faint()));
    }
    let Some(path) = c.path.as_deref() else { return };
    if !c.fixed() {
        ui.separator();
        own(ui, cx, path);
    }
    if row(ui, true, icons::COPY, "Copy the path") {
        ui.ctx().copy_text(path.into());
    }
}
fn own(ui: &mut Ui, cx: &mut Cx, path: &str) {
    if let Some((what, name)) = Named::of_file(path) {
        crate::naming::menu(ui, cx, what, name);
        ui.separator();
    } else {
        let on = deed::free(cx);
        if row(ui, on, icons::TEXTBOX, "Rename or move …") {
            deed::rename_this(cx, path.into());
        }
        if row(ui, on, icons::TRASH, "Delete …") {
            deed::delete_these(cx, vec![path.into()]);
        }
    }
}
fn several(ui: &mut Ui, cx: &mut Cx, picked: Vec<String>) {
    let on = deed::chosen(cx);
    if row(ui, on, icons::FOLDER_OPEN, "Move to a folder …") {
        deed::relocate(cx);
    }
    if row(ui, on, icons::TRASH, &format!("Delete {} files …", picked.len())) {
        deed::delete_these(cx, picked);
    }
}
fn row(ui: &mut Ui, on: bool, icon: &str, text: &str) -> bool {
    let hit = ui.add_enabled(on, egui::Button::new(format!("{icon}   {text}"))).clicked();
    if hit {
        ui.close();
    }
    hit
}
fn shows_values(path: &str) -> bool {
    path.ends_with(".toml") && !["scenes/", "prefabs/"].iter().any(|d| path.starts_with(d)) && !packs::holds(path)
}
pub fn run(cx: &mut Cx, a: &Asset) {
    match a.kind {
        AssetKind::Material if viewport::stick::sticks(cx, &a.name) => viewport::stick::stick(cx, &a.name),
        AssetKind::Material => {
            for i in cx.ed.select.items().to_vec() {
                if let Err(e) = viewport::put_on(cx, i, &a.name) {
                    cx.ed.toasts.add(Tone::Bad, format!("{e:#}"));
                }
            }
        }
        AssetKind::Sound => cx.ed.ask(Ask::Listen(a.name.clone())),
        k if k.stands() => viewport::place(cx, a),
        _ => {}
    }
}
fn thing(ui: &mut Ui, cx: &mut Cx, e: &Entry) {
    let k = e.asset.kind;
    let sticks = k == AssetKind::Material && viewport::stick::sticks(cx, &e.asset.name);
    let main = match k {
        AssetKind::Material if sticks => Some((icons::STICKER, "Stick it where the camera looks")),
        AssetKind::Material => Some((icons::PAINT_BUCKET, "Put on the selection")),
        AssetKind::Sound => Some((icons::PLAY, "Listen")),
        k if k.stands() => Some((icons::PLUS_CIRCLE, "Place where the camera looks")),
        _ => None,
    };
    let on = k != AssetKind::Material || sticks || !cx.ed.select.is_empty();
    if main.is_some_and(|(i, t)| row(ui, on, i, t)) {
        run(cx, &e.asset);
    }
    let packed = e.pack.is_some();
    if k == AssetKind::Material && !packed && row(ui, true, icons::PALETTE, "Change it") {
        cx.ed.open_material(&e.asset.name);
    }
    if k == AssetKind::Effect {
        if row(ui, !cx.ed.select.is_empty(), icons::HAND_ARROW_DOWN, "Give it to the selection") {
            crate::effects::give(cx, &e.asset.name);
        }
        if row(ui, true, icons::SLIDERS_HORIZONTAL, "Change it") {
            cx.ed.open_effect(&e.asset.name);
        }
    }
    let moves = k == AssetKind::Sprite && e.file.extension().is_some_and(|x| x == "toml");
    if moves && row(ui, true, icons::SLIDERS_HORIZONTAL, "Show it in motion") {
        cx.ed.open_figure(&format!("sprites/{}.toml", e.asset.name), "", "");
    }
    if k == AssetKind::Prefab && !packed && row(ui, !cx.ed.play.on(), icons::SIGN_IN, "Open a copy in the scene") {
        crate::inside::find(cx, &e.asset);
    }
    if k == AssetKind::Prefab && row(ui, !cx.ed.play.on(), icons::INTERSECT, "Make a variant …") {
        crate::edits::variant::ask(cx, e.asset.name.clone());
    }
    if row(ui, true, icons::SELECTION_ALL, "Select everything that uses it") {
        let used = super::uses(cx, &e.asset);
        cx.ed.toasts.add(Tone::Info, format!("Used by {}", crate::edits::count(used.len())));
        cx.ed.select.set(used);
    }
    if row(ui, true, icons::FILE_MAGNIFYING_GLASS, "Find it in all files") {
        cx.ed.find_in("find", &format!("\"{}\"", e.asset.name));
    }
    if k != AssetKind::Sound && row(ui, true, icons::EYEDROPPER, "Show what looks like it") {
        cx.ed.find_in("library", &format!("{}{}", super::LIKE, e.asset.name));
    }
    if row(ui, true, icons::COPY, "Copy the name") {
        ui.ctx().copy_text(e.asset.name.clone());
    }
    if k == AssetKind::Material && e.own {
        ui.separator();
        crate::naming::menu(ui, cx, Named::Material, &e.asset.name);
        ui.separator();
    }
    if let Some(p) = e.path.as_deref().filter(|p| shows_values(p) && k != AssetKind::Effect)
        && row(ui, true, icons::TABLE, "Show its values")
    {
        cx.ed.open_data(p);
    }
    let text = e.file.extension().is_some_and(|x| x == "toml") && (e.own || packed || k != AssetKind::Effect);
    if text && row(ui, true, icons::FILE_TEXT, "Open the text") {
        let line = if k == AssetKind::Material { line_of(&e.file, &e.asset.name) } else { 1 };
        cx.ed.open_file(&format!("{}:{line}", e.file.display()));
    }
}
fn line_of(f: &std::path::Path, name: &str) -> usize {
    let t = std::fs::read_to_string(f).unwrap_or_default();
    t.lines().position(|l| l.trim_start().starts_with(&format!("[{name}]"))).unwrap_or(0) + 1
}
