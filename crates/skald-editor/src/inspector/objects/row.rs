use crate::{
    editor::Cx,
    inspector::form::LEFT,
    named::Named,
    theme::{self, ROW, icons, widgets},
};
use egui::{Align2, FontId, Rect, RichText, Sense, Ui, UiBuilder, pos2, vec2};
use skald_edit::actions::Author;

const NOTE: f32 = 52.0;

#[derive(Default)]
pub struct Row<'a> {
    pub path: &'a str,
    pub title: &'a str,
    pub help: &'a str,
    pub usual: String,
    pub level: usize,
    pub own: bool,
    pub differs: bool,
    pub below: Option<String>,
    pub back: Option<String>,
    pub by: Option<(Author, String)>,
}

pub fn show(
    ui: &mut Ui,
    cx: &mut Cx,
    row: &Row,
    menu: impl FnOnce(&mut Ui, &mut Cx),
    body: impl FnOnce(&mut Ui, &mut Cx),
) -> bool {
    let all = ui.available_width();
    let left = (all * LEFT).clamp(76.0, 190.0);
    let mut back = false;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let (r, resp) = ui.allocate_exact_size(vec2(left, ROW), Sense::click());
        if row.differs || row.by.is_some() {
            let bar = Rect::from_min_size(r.min + vec2(1.0, 3.0), vec2(3.0, ROW - 6.0));
            ui.painter().rect_filled(bar, 1.0, if row.by.is_some() { theme::AGENT } else { theme::ACCENT });
        }
        let ink = if row.own { theme::BRIGHT } else { theme::WEAK };
        let front = 10.0 + 10.0 * row.level as f32;
        let name = widgets::cut(ui, row.title, 12.0, ink, left - front - 4.0);
        ui.painter().galley(r.left_center() + vec2(front, -name.size().y / 2.0), name, ink);
        let resp = resp.on_hover_ui(|ui| tip(ui, row));
        resp.says(row.title);
        if let Some((by, was)) = &row.by {
            resp.by(by).was(was);
        }
        resp.context_menu(|ui| menu(ui, cx));
        let beside = match (&row.by, &row.below) {
            (Some((by, was)), _) => Some((was, theme::AGENT, format!("{} changed this, it was {was}", by.title()))),
            (_, Some(below)) => Some((below, theme::FAINT, format!("The prefab says {below}"))),
            _ => None,
        };
        let note = if beside.is_some() { NOTE } else { 0.0 };
        let w = all - left - 4.0 - 22.0 - note;
        let top = r.right_top() + vec2(4.0, 0.0);
        let place = UiBuilder::new().max_rect(Rect::from_min_size(top, vec2(w, ROW)));
        ui.scope_builder(place, |ui| {
            ui.set_width(w);
            ui.push_id(row.path, |ui| ui.label_inputs_by(resp.id, |ui| body(ui, cx)));
        });
        if let Some((text, ink, tip)) = beside {
            let r = Rect::from_min_size(pos2(top.x + w + 2.0, top.y), vec2(NOTE - 2.0, ROW));
            let text = widgets::cut(ui, &format!("({text})"), 11.0, ink, NOTE - 4.0);
            let hover = ui.interact(r, ui.scope_id().with((row.path, "prefab")), Sense::hover());
            ui.painter().galley(r.left_center() + vec2(2.0, -text.size().y / 2.0), text, ink);
            hover.on_hover_text(tip);
        }
        if let Some(what) = &row.back {
            let r = Rect::from_min_size(pos2(top.x + w + note + 2.0, top.y), vec2(20.0, ROW));
            let b = ui.interact(r, ui.scope_id().with((row.path, "reset")), Sense::click());
            b.named(egui::Role::Button, &format!("Reset {}", row.title));
            let ink = if b.hovered() { theme::ACCENT } else { theme::FAINT };
            let font = FontId::proportional(12.5);
            ui.painter().text(r.center(), Align2::CENTER_CENTER, icons::ARROW_U_UP_LEFT, font, ink);
            back = b.on_hover_text(what).clicked();
        }
    });
    back
}
fn tip(ui: &mut Ui, row: &Row) {
    ui.set_max_width(330.0);
    ui.label(theme::strong(row.title));
    if !row.help.is_empty() {
        ui.label(row.help);
    }
    let line = if row.usual.is_empty() { row.path.to_string() } else { format!("{} = {}", row.path, row.usual) };
    ui.label(RichText::new(line).monospace().size(11.0).color(theme::FAINT));
}
