//! Oben: welcher Bogen offen ist, was dazukommt und was auf der Bühne zu sehen ist.
use super::{
    begin, create_piece,
    read::{Doc, Sort},
};
use crate::{
    editor::Cx,
    flat2d::table::View,
    prompt::Prompt,
    theme::{self, icons, widgets},
};
use egui::{ComboBox, Ui};
use skald_core::{files, scene::flat2d::ENDINGS};
use skald_edit::Project;
use std::path::PathBuf;

pub fn ui(ui: &mut Ui, cx: &mut Cx, doc: Option<&Doc>) {
    ui.add_space(3.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        ui.add_space(6.0);
        choose(ui, cx);
        let Some(doc) = doc else { return };
        let bones = !doc.desc.bone.is_empty();
        add(ui, cx, bones);
        ui.separator();
        let f = &mut cx.ed.flat.figs;
        if bones {
            if widgets::tool(ui, true, !f.bare, theme::icon(icons::BONE), "Show the bones", 26.0).clicked() {
                f.bare = !f.bare;
            }
        } else if widgets::tool(ui, true, f.ghost, theme::icon(icons::GHOST), "The picture before shines through", 26.0)
            .clicked()
        {
            f.ghost = !f.ghost;
        }
        if widgets::mini(ui, icons::CORNERS_OUT, "The whole figure").clicked() {
            f.view = View::default();
        }
        if widgets::mini(ui, icons::FILE_TEXT, "All of this file as fields").clicked() {
            let file = f.path();
            cx.ed.open_data(&file);
        }
    });
    ui.add_space(2.0);
}
/// Was in diese Datei noch gehört: gemalte Bewegungen, oder Knochen und was an ihnen hängt
fn add(ui: &mut Ui, cx: &mut Cx, bones: bool) {
    let all: &[Sort] = if bones { &[Sort::Motion, Sort::Bone, Sort::Part, Sort::Reach] } else { &[Sort::Clip] };
    let menu = ui.menu_button(icons::PLUS, |ui| {
        ui.set_min_width(140.0);
        for sort in all {
            if ui.button(format!("{}  New {} …", sort.icon(), sort.key())).clicked() {
                cx.ed.flat.figs.asked = *sort;
                let (title, hint) = (format!("New {}", sort.key()), "What is it called? Scripts use this name");
                cx.ed.prompt = Some(Prompt::new(&title, hint, "", create_piece));
                ui.close();
            }
        }
    });
    crate::named::Named::named(&menu.response, egui::Role::Button, "Add to this figure");
    menu.response.on_hover_text("Add to this figure");
}
fn choose(ui: &mut Ui, cx: &mut Cx) {
    let now = cx.ed.flat.figs.file.clone();
    let shown = if now.is_empty() { "Choose a sprite" } else { &now };
    let (mut open, mut new) = (None, None);
    let list =
        ComboBox::from_id_salt("figs").width(170.0).selected_text(shown).icon(widgets::caret).show_ui(ui, |ui| {
            let p = &cx.ed.docs.p;
            let own = names(p, |e| e == "toml");
            for n in &own {
                if ui.selectable_label(*n == now, n).clicked() {
                    open = Some(n.clone());
                }
            }
            // `hero_n` sind Normalen, `hero_g` leuchtet
            let beside = |n: &String| ["_n", "_g", "_glow"].iter().any(|e| n.ends_with(e)) || own.contains(n);
            for n in names(p, |e| ENDINGS.contains(&e)).into_iter().filter(|n| !beside(n)) {
                if ui.selectable_label(false, format!("{}  New from the picture {n}", icons::PLUS)).clicked() {
                    new = Some(n);
                }
            }
            if ui.selectable_label(false, format!("{}  New sprite …", icons::PLUS)).clicked() {
                cx.ed.run("sprites.new");
            }
        });
    crate::named::Named::named(&list.response, egui::Role::ComboBox, "Sprite");
    if let Some(n) = open {
        cx.ed.flat.figs.open(&n);
    }
    if let Some(n) = new {
        begin(cx, &n);
    }
}
/// Dateien in `sprites/` ohne Ordner und Endung
fn names(p: &Project, good: impl Fn(&str) -> bool) -> Vec<String> {
    let dir = p.game().join("sprites");
    let good = |f: &PathBuf| f.extension().and_then(|e| e.to_str()).is_some_and(&good);
    let name = |f: PathBuf| Some(f.strip_prefix(&dir).ok()?.with_extension("").to_str()?.replace('\\', "/"));
    let mut v: Vec<String> = files::walk(&dir).into_iter().filter(good).filter_map(name).collect();
    v.sort();
    v.dedup();
    v
}
