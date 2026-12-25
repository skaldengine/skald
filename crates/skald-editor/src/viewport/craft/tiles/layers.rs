//! Ebenen einer 2D-Szene, die vorderste oben: zeigen und verstecken, umordnen, neue anlegen, auf einer malen.
use super::board;
use crate::{
    editor::Cx,
    theme::{self, icons, widgets},
    toast::Tone,
};
use egui::{RichText, Ui};
use skald_edit::{Info, ThingId, Value, json};

/// Was eine neue Ebene mitbringt: Name im Menü, eigener Name, Werte, liegt sie vor der Spielebene?
type New = (&'static str, &'static str, fn() -> Value, bool);
const NEW: [New; 3] = [
    ("In front, passes by faster", "front", || json!({ "parallax": 1.3, "lit": 0 }), true),
    ("Moves with the game", "detail", || json!({}), true),
    ("Far behind, moves slower", "back", || json!({ "parallax": 0.5, "lit": 0, "haze": 0.3 }), false),
];

pub fn ui(ui: &mut Ui, cx: &mut Cx) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(theme::strong("Layers, the front one first").size(12.5).color(theme::BRIGHT));
        let menu = ui.menu_button(icons::PLUS, |ui| {
            for n in NEW {
                if ui.button(n.0).clicked() {
                    add(cx, n);
                    ui.close();
                }
            }
        });
        crate::named::Named::named(&menu.response, egui::Role::Button, "New layer");
        menu.response.on_hover_text("New layer");
    });
    let all = board::all(cx, "layer");
    let on = board::map(cx).map(|m| board::layer_of(cx, m));
    if !all.iter().any(|l| l.name == "main") {
        ui.label(RichText::new("main is there without being written").size(11.5).color(theme::FAINT));
    }
    ui.spacing_mut().item_spacing.y = 1.0;
    for (i, l) in all.iter().enumerate().rev() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let shown = cx.ed.docs.p.get(l.id, "visible") != Some(json!(false));
            let eye = if shown { icons::EYE } else { icons::EYE_SLASH };
            if widgets::mini(ui, eye, "Show or hide it, in the game as well").clicked() {
                let id = l.id;
                cx.ed.edit("Show or hide a layer", |p| {
                    if shown { p.set(id, "visible", json!(false)) } else { p.unset(id, "visible") }
                });
            }
            let wide = ui.available_width() - 86.0;
            let b = egui::Button::selectable(on.as_ref() == Some(&l.name), &l.name).min_size(egui::vec2(wide, 22.0));
            if ui.add(b).on_hover_text("Select it, and paint on its first map").clicked() {
                choose(cx, l);
            }
            if i + 1 < all.len() && widgets::mini(ui, icons::CARET_UP, "Further to the front").clicked() {
                swap(cx, l, &all[i + 1]);
            }
            if i > 0 && widgets::mini(ui, icons::CARET_DOWN, "Further back").clicked() {
                swap(cx, &all[i - 1], l);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if widgets::mini(ui, icons::TRASH, "Delete this layer, if nothing is on it").clicked() {
                    remove(cx, l);
                }
            });
        });
    }
}
fn choose(cx: &mut Cx, l: &Info) {
    cx.ed.select.only(l.id);
    cx.ed.show.push("inspector".into());
    let maps = board::all(cx, "map");
    if let Some(m) = maps.iter().find(|m| board::layer_of(cx, m.id) == l.name) {
        cx.ed.look.craft.tiles.map = Some(m.id);
    }
}
/// Eine Ebene, die noch jemand nennt, fehlte der Szene beim nächsten Laden
fn remove(cx: &mut Cx, l: &Info) {
    let list = cx.ed.docs.list();
    let on = |i: &&Info| {
        let of = |k: &str| cx.ed.docs.p.get(i.id, k).is_some_and(|v| v.as_str() == Some(l.name.as_str()));
        i.id != l.id && (of("layer") || of("sprite.layer"))
    };
    let n = list.iter().filter(on).count();
    if n > 0 {
        let what = if n == 1 { "One thing is".into() } else { format!("{n} things are") };
        let t = format!("{what} on the layer {}. Move or delete that first", l.name);
        return cx.ed.toasts.add(Tone::Info, t);
    }
    cx.ed.edit("Delete a layer", |p| p.delete(&[l.id.into()]));
}
/// `back` kommt vor `front`
fn swap(cx: &mut Cx, back: &Info, front: &Info) {
    let (id, file, after) = (back.id, front.file.clone(), front.id);
    cx.ed.edit("Move a layer", |p| p.move_to(&[id], &file, Some(after)));
}
fn add(cx: &mut Cx, (_, name, values, front): New) {
    let all = board::all(cx, "layer");
    let main = cx.ed.docs.main();
    let mut v = values();
    v["name"] = cx.ed.docs.p.free_name(&main, name).into();
    let file = all.last().map_or(main, |l| l.file.clone());
    // Hinter der letzten heißt ganz vorn, vor der ersten ganz hinten
    let first = all.first().map(|l| l.file.clone());
    let new = cx.ed.edit("New layer", |p| {
        let id = p.add_table(&file, "layer", true, v)?;
        if front {
            if let Some(l) = all.last() {
                p.move_to(&[id], &l.file, Some(l.id))?;
            }
        } else if let (Some(f), Some(l)) = (first, all.first()) {
            let before = before(&p.list(&f), l.id);
            p.move_to(&[id], &f, before)?;
        }
        Ok(id)
    });
    if let Some(id) = new {
        cx.ed.select.only(id);
        cx.ed.show.push("inspector".into());
    }
}
/// Was in der Datei gerade vor diesem steht
fn before(all: &[Info], id: ThingId) -> Option<ThingId> {
    let i = all.iter().position(|i| i.id == id)?;
    i.checked_sub(1).map(|k| all[k].id)
}
