use super::{deeds, head};
use crate::{
    editor::Cx,
    named::Named,
    theme::{self, icons, widgets},
};
use egui::{Align2, Color32, FontId, ScrollArea, Sense, Ui, pos2, vec2};
use skald_screen::{Block, Screen};

pub fn ui(ui: &mut Ui, cx: &mut Cx, s: &Screen) {
    ui.add_space(4.0);
    ui.push_id("blocks", |ui| {
        ui.named(egui::Role::Group, "Blocks");
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let chosen = cx.ed.screens.pick.is_none();
            if row(ui, icons::MONITOR, "Screen", "", 0, chosen).clicked() {
                cx.ed.screens.pick = None;
            }
            for b in &s.blocks {
                let chosen = cx.ed.screens.pick.as_deref() == Some(b.name.as_str());
                let level = b.name.matches('/').count() + 1;
                let r = row(ui, head::sign(b.kind), b.last(), &says(b), level, chosen);
                if r.clicked() || r.secondary_clicked() {
                    cx.ed.screens.pick = Some(b.name.clone());
                }
                if r.double_clicked() {
                    deeds::ask_name(cx);
                }
                r.context_menu(|ui| menu(ui, cx));
            }
        });
    });
}
fn says(b: &Block) -> String {
    let word = |key: &str| b.values.get(key).and_then(|v| v.as_str());
    ["text", "each", "icon", "image", "draw", "make"].iter().find_map(|k| word(k)).unwrap_or_default().to_string()
}
fn row(ui: &mut Ui, sign: &str, name: &str, more: &str, level: usize, chosen: bool) -> egui::Response {
    let (r, a) = ui.allocate_exact_size(vec2(ui.available_width(), theme::ROW), Sense::click());
    a.named(egui::Role::Row, name).on(chosen).level(level);
    if !more.is_empty() {
        a.holds(more);
    }
    let back = match (chosen, a.hovered()) {
        (true, _) => theme::SELECT,
        (_, true) => theme::HOVER,
        _ => Color32::TRANSPARENT,
    };
    let g = ui.painter_at(r);
    g.rect_filled(r, 0.0, back);
    let left = r.left() + 8.0 + level as f32 * 12.0;
    let ink = if chosen { theme::ACCENT } else { theme::WEAK };
    g.text(pos2(left, r.center().y), Align2::LEFT_CENTER, sign, FontId::proportional(13.0), ink);
    let title = widgets::cut(ui, name, 12.5, theme::TEXT, r.right() - left - 24.0);
    let end = left + 24.0 + title.size().x;
    g.galley(pos2(left + 18.0, r.center().y - title.size().y / 2.0), title, theme::TEXT);
    if !more.is_empty() && r.right() - end > 30.0 {
        let more = widgets::cut(ui, more, 11.0, theme::FAINT, r.right() - end - 6.0);
        g.galley(pos2(end, r.center().y - more.size().y / 2.0), more, theme::FAINT);
    }
    a
}
pub fn menu(ui: &mut Ui, cx: &mut Cx) {
    ui.set_min_width(170.0);
    ui.menu_button(format!("{}  Add a block", icons::PLUS), |ui| head::kinds(ui, cx));
    if deeds::picked(cx).is_none() {
        return;
    }
    ui.separator();
    if ui.button(format!("{}  Rename …", icons::TEXTBOX)).clicked() {
        deeds::ask_name(cx);
        ui.close();
    }
    let all = [
        (icons::COPY_SIMPLE, "Duplicate", "screens.twice"),
        (icons::ARROW_UP, "Move forward", "screens.earlier"),
        (icons::ARROW_DOWN, "Move back", "screens.later"),
        (icons::TRASH, "Delete", "screens.delete"),
    ];
    for (sign, title, id) in all {
        if ui.button(format!("{sign}  {title}")).clicked() {
            cx.ed.run(id);
            ui.close();
        }
    }
}
