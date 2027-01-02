use crate::{
    editor::Cx,
    inspector::cell::{NARROW, Slots},
    named::Named,
    review::Told,
    theme::{self, ROW, icons, widgets},
};
use egui::{Align2, FontId, Rect, RichText, Sense, Ui, vec2};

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
    pub many: bool,
    pub below: Option<String>,
    pub back: Option<String>,
    pub by: Option<&'a Told>,
}

pub fn show(
    ui: &mut Ui,
    cx: &mut Cx,
    row: &Row,
    menu: impl FnOnce(&mut Ui, &mut Cx),
    body: impl FnOnce(&mut Ui, &mut Cx),
) -> bool {
    let wide = ui.available_width();
    let note = if row.below.is_some() { NOTE } else { 0.0 };
    let slots = Slots::new(wide, note, row.many && wide < NARROW);
    let mut back = false;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let (r, resp) = ui.allocate_exact_size(vec2(slots.name, ROW), Sense::CLICK);
        if row.differs || row.by.is_some() {
            let bar = Rect::from_min_size(r.min + vec2(1.0, 3.0), vec2(3.0, ROW - 6.0));
            ui.painter().rect_filled(bar, 1.0, if row.by.is_some() { theme::agent() } else { theme::accent() });
        }
        let ink = if row.own { theme::text() } else { theme::weak() };
        let front = 10.0 + 10.0 * row.level as f32;
        let name = widgets::cut(ui, row.title, 12.5, ink, slots.name - front - 4.0);
        ui.painter().galley(r.left_center() + vec2(front, -name.size().y / 2.0), name, ink);
        let resp = resp.on_hover_ui(|ui| tip(ui, row));
        resp.says(row.title);
        if let Some(told) = row.by {
            resp.by(&told.by).was(&told.was);
        }
        resp.context_menu(|ui| menu(ui, cx));
        slots.show(ui, r.min, |ui| {
            ui.push_id(row.path, |ui| ui.label_inputs_by(resp.id, |ui| body(ui, cx)));
        });
        if let Some(below) = &row.below {
            let r = Slots::at(slots.note, r.min);
            let text = widgets::cut(ui, &format!("({below})"), 11.0, theme::faint(), NOTE - 4.0);
            let hover = ui.interact(r, ui.scope_id().with((row.path, "prefab")), Sense::hover());
            ui.painter().galley(r.left_center() + vec2(2.0, -text.size().y / 2.0), text, theme::faint());
            hover.on_hover_text(format!("The prefab says {below}"));
        }
        if let Some(what) = &row.back {
            let r = Slots::at(slots.back, r.min);
            let b = ui.interact(r, ui.scope_id().with((row.path, "reset")), Sense::CLICK);
            b.named(egui::Role::Button, &format!("Reset {}", row.title));
            let ink = if b.hovered() { theme::accent() } else { theme::faint() };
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
    ui.label(RichText::new(line).monospace().size(11.0).color(theme::faint()));
}
