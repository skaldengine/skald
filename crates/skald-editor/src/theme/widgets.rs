use super::{ROUND, icon, icons, strong};
use crate::named::Named;
use egui::{
    Align2, Color32, FontId, Frame, Key, Margin, Response, RichText, Sense, Stroke, StrokeKind, TextEdit, Ui, Vec2,
    text::{LayoutJob, TextWrapping},
    vec2,
};

pub fn tool(ui: &mut Ui, on: bool, down: bool, i: RichText, tip: &str, width: f32) -> Response {
    tool_as(ui, on, down, i, tip, vec2(width, 26.0))
}
pub fn tool_as(ui: &mut Ui, on: bool, down: bool, i: RichText, tip: &str, size: Vec2) -> Response {
    let sense = if on { Sense::click() } else { Sense::hover() };
    let (r, resp) = ui.allocate_exact_size(size, sense);
    resp.named(egui::Role::Button, tip.split("  (").next().unwrap_or(tip));
    if down {
        resp.on(true);
    }
    if !ui.is_rect_visible(r) {
        return resp;
    }
    let inner = r.shrink2(vec2(1.0, 2.0));
    let fill = match (down, on && resp.is_pointer_button_down_on(), on && resp.hovered()) {
        (true, ..) => super::accent(),
        (_, true, _) => super::pressed(),
        (_, _, true) => super::hover(),
        _ => Color32::TRANSPARENT,
    };
    ui.painter().rect_filled(inner, ROUND, fill);
    let i = if down { i.color(super::on_accent()) } else { i };
    let job = egui::WidgetText::from(i).into_galley(ui, None, f32::INFINITY, egui::TextStyle::Body);
    let at = Align2::CENTER_CENTER.align_size_within_rect(job.size(), r).min;
    let color = if resp.hovered() { super::bright() } else { super::text() };
    let p = if on { ui.painter().clone() } else { ui.painter().with_clip_rect(r) };
    if on {
        p.galley(at, job, color);
    } else {
        p.galley_with_override_text_color(at, job, super::faint().gamma_multiply(0.7));
    }
    resp.on_hover_text(tip)
}
pub fn mini(ui: &mut Ui, i: &str, tip: &str) -> Response {
    tool(ui, true, false, icon(i).color(super::weak()), tip, 26.0)
}
pub fn chip(ui: &mut Ui, text: &str, on: bool) -> Response {
    let font = if on { super::bold(12.5) } else { FontId::proportional(12.5) };
    let wide = ui.painter().layout_no_wrap(text.into(), super::bold(12.5), super::text()).size().x;
    let (r, resp) = ui.allocate_exact_size(vec2(wide + 20.0, 28.0), Sense::click());
    resp.named(egui::Role::Button, text).on(on);
    if on || resp.hovered() {
        ui.painter().rect_filled(r, 8.0, if on { super::raised() } else { super::hover() });
    }
    let ink = if on || resp.hovered() { super::bright() } else { super::weak() };
    ui.painter().text(r.center(), Align2::CENTER_CENTER, text, font, ink);
    resp
}

pub fn search(ui: &mut Ui, text: &mut String, hint: &str) -> bool {
    search_as(ui, text, hint, hint)
}
pub fn search_as(ui: &mut Ui, text: &mut String, hint: &str, name: &str) -> bool {
    let before = text.clone();
    field(ui, text, hint).node(|n| n.set_placeholder(name));
    *text != before
}
pub fn line(ui: &mut Ui, title: &str, text: &mut String, hint: &str) -> bool {
    let label = ui.label(RichText::new(title).size(12.0).color(super::weak())).id;
    let field = TextEdit::singleline(text).hint_text(hint).desired_width(f32::INFINITY).margin(vec2(8.0, 5.0));
    let field = ui.add(field).labelled_by(label);
    field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
}
pub fn field(ui: &mut Ui, text: &mut String, hint: &str) -> Response {
    let shown =
        Frame::new().fill(super::field()).corner_radius(8).inner_margin(Margin::symmetric(8, 3)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                ui.label(RichText::new(icons::MAGNIFYING_GLASS).color(super::weak()));
                let w = ui.available_width() - if text.is_empty() { 0.0 } else { 20.0 };
                let r = ui.add(
                    TextEdit::singleline(text)
                        .hint_text(hint)
                        .frame(Frame::NONE)
                        .align(egui::Align2::LEFT_CENTER)
                        .desired_width(w),
                );
                if !text.is_empty() {
                    let x = ui.add(egui::Label::new(icons::X).sense(Sense::click()));
                    x.named(egui::Role::Button, "Clear");
                    if x.clicked() {
                        text.clear();
                    }
                }
                r
            })
            .inner
        });
    if shown.inner.has_focus() {
        let line = Stroke::new(1.5, super::accent());
        ui.painter().rect_stroke(shown.response.rect, 8.0, line, StrokeKind::Inside);
    }
    shown.inner
}
pub fn caret(ui: &Ui, r: egui::Rect, v: &egui::style::WidgetVisuals, _open: bool) {
    let font = FontId::proportional(10.5);
    ui.painter().text(
        r.center(),
        Align2::CENTER_CENTER,
        icons::CARET_DOWN,
        font,
        v.fg_stroke.color.gamma_multiply(0.7),
    );
}
pub fn pair(ui: &mut Ui, title: &str, below: &str, open: bool) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
    resp.named(egui::Role::Row, title).unfolds(open).holds(below);
    if resp.hovered() || open {
        ui.painter().rect_filled(r, ROUND, if open { super::raised() } else { super::hover() });
    }
    let caret = if open { icons::CARET_DOWN } else { icons::CARET_RIGHT };
    let font = FontId::proportional(11.0);
    ui.painter().text(r.left_center() + vec2(8.0, 0.0), Align2::LEFT_CENTER, caret, font, super::weak());
    let wide = r.width() - 34.0;
    let title = cut(ui, title, 13.0, super::bright(), wide);
    let below = cut(ui, below, 11.0, super::weak(), wide);
    ui.painter().galley(r.min + vec2(26.0, 3.0), title, super::bright());
    ui.painter().galley(r.min + vec2(26.0, 20.0), below, super::weak());
    resp
}
pub fn cut(ui: &Ui, text: &str, size: f32, color: Color32, width: f32) -> std::sync::Arc<egui::Galley> {
    cut_as(ui, text, FontId::proportional(size), color, width)
}
pub fn cut_as(ui: &Ui, text: &str, font: FontId, color: Color32, width: f32) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::simple_singleline(text.into(), font, color);
    job.wrap = TextWrapping::truncate_at_width(width.max(10.0));
    ui.painter().layout_job(job)
}
pub fn empty(ui: &mut Ui, i: &str, title: &str, more: &str) {
    let r = ui.available_rect_before_wrap();
    let p = ui.painter();
    p.text(r.center() - vec2(0.0, 26.0), Align2::CENTER_CENTER, i, FontId::proportional(32.0), super::edge());
    p.text(r.center() + vec2(0.0, 6.0), Align2::CENTER_CENTER, title, FontId::proportional(13.0), super::weak());
    let job = p.layout(more.into(), FontId::proportional(11.5), super::faint(), (r.width() - 40.0).max(60.0));
    p.galley(r.center() + vec2(-job.size().x / 2.0, 22.0), job, super::faint());
    ui.allocate_rect(r, Sense::hover()).says(&format!("{title}. {more}"));
}
pub fn open_section(ui: &mut Ui, title: &str, open: bool) {
    let id = ui.make_persistent_id(("section", title));
    ui.data_mut(|d| d.insert_persisted(id, open));
}
pub fn section(ui: &mut Ui, title: &str, i: &str, open: bool, right: impl FnOnce(&mut Ui)) -> bool {
    section_as(ui, title, title, i, open, right)
}
pub fn section_as(ui: &mut Ui, key: &str, title: &str, i: &str, open: bool, right: impl FnOnce(&mut Ui)) -> bool {
    let id = ui.make_persistent_id(("section", key));
    let mut open = ui.data_mut(|d| *d.get_persisted_mut_or(id, open));
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
    resp.named(egui::Role::DisclosureTriangle, title).unfolds(open);
    let p = ui.painter();
    p.hline(ui.clip_rect().x_range(), r.top(), Stroke::new(1.0, super::line()));
    let r = r.with_min_y(r.top() + 2.0);
    p.text(r.left_center() + vec2(10.0, 0.0), Align2::CENTER_CENTER, i, FontId::proportional(15.0), super::weak());
    let t = egui::WidgetText::from(strong(title).size(13.0)).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        (r.width() - 60.0).max(20.0),
        egui::TextStyle::Body,
    );
    let end = r.left() + 26.0 + t.size().x;
    ui.painter().galley(r.left_center() + vec2(26.0, -t.size().y / 2.0), t, super::bright());
    if !open || resp.hovered() {
        let caret = if open { icons::CARET_DOWN } else { icons::CARET_RIGHT };
        let at = egui::pos2(end + 12.0, r.center().y);
        ui.painter().text(at, Align2::CENTER_CENTER, caret, FontId::proportional(11.0), super::weak());
    }
    let side = r.with_min_x(r.right() - 90.0);
    let mut ui2 =
        ui.new_child(egui::UiBuilder::new().max_rect(side).layout(egui::Layout::right_to_left(egui::Align::Center)));
    right(&mut ui2);
    if resp.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_persisted(id, open));
    }
    open
}
pub fn more(ui: &mut Ui, title: &str, count: usize, open: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::click());
    resp.named(egui::Role::DisclosureTriangle, title).unfolds(open).holds(&count.to_string());
    if resp.hovered() {
        ui.painter().rect_filled(r, ROUND, super::raised());
    }
    let ink = if resp.hovered() { super::text() } else { super::weak() };
    let caret = if open { icons::CARET_UP } else { icons::CARET_DOWN };
    let text = if open { "Show less".to_string() } else { format!("{count} more") };
    let p = ui.painter();
    p.text(r.left_center() + vec2(14.0, 0.0), Align2::CENTER_CENTER, caret, FontId::proportional(11.0), ink);
    p.text(r.left_center() + vec2(26.0, 0.0), Align2::LEFT_CENTER, text, FontId::proportional(12.5), ink);
    resp.clicked()
}
