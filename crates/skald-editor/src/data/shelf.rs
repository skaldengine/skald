//! Die Tabellen der offenen Datei als Liste, und die Zeile, die auch andere Listen benutzen.
use super::{edit, kinds, list::Entry};
use crate::named::Named;
use crate::{
    editor::Cx,
    theme::{self, ROW, widgets},
};
use egui::{Align2, Color32, FontId, Response, ScrollArea, Sense, Ui, pos2, vec2};

pub fn tables(ui: &mut Ui, cx: &mut Cx, kind: &'static kinds::Kind, all: &[Entry]) {
    let mut seek = std::mem::take(&mut cx.ed.data.seek);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let w = ui.available_width() - 30.0;
        ui.allocate_ui(vec2(w, 26.0), |ui| widgets::search(ui, &mut seek, "Search in this file"));
        edit::add(ui, cx, kind);
    });
    ui.add_space(4.0);
    let hit = |e: &&Entry| format!("{} {}", e.group, e.title).to_lowercase().contains(&seek.to_lowercase());
    let all: Vec<&Entry> = all.iter().filter(hit).collect();
    let mut pick = None;
    ScrollArea::vertical().auto_shrink(false).id_salt("tables").show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for own in all.chunk_by(|a, b| a.group == b.group) {
            let group = &own[0].group;
            if !group.is_empty() {
                ui.add_space(4.0);
                let (r, head) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
                head.says(group);
                let title = crate::inspector::names::plain(group);
                let font = FontId::proportional(11.5);
                ui.painter().text(r.left_center() + vec2(6.0, 0.0), Align2::LEFT_CENTER, title, font, theme::FAINT);
            }
            for e in own {
                let on = cx.ed.data.pick.as_ref().is_some_and(|p| p.0 == e.id && p.1 == e.at);
                let depth = if group.is_empty() { 6.0 } else { 16.0 };
                if row(ui, on, depth, "", &e.title, "").clicked() {
                    pick = Some((e.id, e.at.clone()));
                }
            }
        }
    });
    cx.ed.data.seek = seek;
    if pick.is_some() {
        cx.ed.data.pick = pick;
        ui.memory_mut(|m| m.focused().into_iter().for_each(|f| m.surrender_focus(f)));
    }
}
/// Zeile einer Dateiliste. `more` steht rechts, meist der Punkt für Ungespeichertes
pub fn row(ui: &mut Ui, on: bool, depth: f32, icon: &str, text: &str, more: &str) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    resp.named(egui::Role::Row, text).on(on);
    if !ui.is_rect_visible(r) {
        return resp;
    }
    let fill = match (on, resp.hovered()) {
        (true, _) => theme::SELECT,
        (_, true) => theme::HOVER,
        _ => Color32::TRANSPARENT,
    };
    ui.painter().rect_filled(r, 3.0, fill);
    let ink = if on { theme::BRIGHT } else { theme::TEXT };
    let mut x = r.left() + depth;
    if !icon.is_empty() {
        ui.painter().text(pos2(x, r.center().y), Align2::LEFT_CENTER, icon, FontId::proportional(13.0), theme::WEAK);
        x += 20.0;
    }
    let t = widgets::cut(ui, text, 12.5, ink, r.right() - x - 16.0);
    let long = t.elided;
    ui.painter().galley(pos2(x, r.center().y - t.size().y / 2.0), t, ink);
    let at = r.right_center() - vec2(6.0, 0.0);
    ui.painter().text(at, Align2::RIGHT_CENTER, more, FontId::proportional(9.0), theme::ACCENT);
    if long { resp.on_hover_text(text) } else { resp }
}
