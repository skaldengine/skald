//! Kleine Bausteine, die überall gleich aussehen: Werkzeugknöpfe, Suchfelder, leere Flächen, Überschriften.
use super::{
    ACCENT, BRIGHT, EDGE, FAINT, HOVER, LINE, ON_ACCENT, PRESSED, RAISED, TEXT, WEAK, WELL, icon, icons, strong,
};
use crate::named::Named;
use egui::{
    Align2, Color32, FontId, Frame, Key, Margin, Response, RichText, Sense, Stroke, TextEdit, Ui,
    text::{LayoutJob, TextWrapping},
    vec2,
};

/// Knopf nur aus einem Symbol. `down`: eingeschaltet
pub fn tool(ui: &mut Ui, on: bool, down: bool, i: RichText, tip: &str, width: f32) -> Response {
    let sense = if on { Sense::click() } else { Sense::hover() };
    let (r, resp) = ui.allocate_exact_size(vec2(width, 26.0), sense);
    resp.named(egui::Role::Button, tip.split("  (").next().unwrap_or(tip));
    if down {
        resp.on(true);
    }
    if !ui.is_rect_visible(r) {
        return resp;
    }
    let inner = r.shrink2(vec2(1.0, 2.0));
    let fill = match (down, on && resp.is_pointer_button_down_on(), on && resp.hovered()) {
        (true, ..) => ACCENT,
        (_, true, _) => PRESSED,
        (_, _, true) => HOVER,
        _ => Color32::TRANSPARENT,
    };
    ui.painter().rect_filled(inner, 4.0, fill);
    let i = if down { i.color(ON_ACCENT) } else { i };
    let job = egui::WidgetText::from(i).into_galley(ui, None, f32::INFINITY, egui::TextStyle::Body);
    let at = Align2::CENTER_CENTER.align_size_within_rect(job.size(), r).min;
    let color = if resp.hovered() { BRIGHT } else { TEXT };
    let p = if on { ui.painter().clone() } else { ui.painter().with_clip_rect(r) };
    if on {
        p.galley(at, job, color);
    } else {
        p.galley_with_override_text_color(at, job, FAINT.gamma_multiply(0.7));
    }
    resp.on_hover_text(tip)
}
/// Kleiner Knopf in Kopfzeilen
pub fn mini(ui: &mut Ui, i: &str, tip: &str) -> Response {
    tool(ui, true, false, icon(i).color(WEAK), tip, 26.0)
}

/// Suchfeld mit Lupe und Kreuz zum Leeren. Rückgabe: Text geändert
pub fn search(ui: &mut Ui, text: &mut String, hint: &str) -> bool {
    let before = text.clone();
    field(ui, text, hint);
    *text != before
}
pub fn line(ui: &mut Ui, title: &str, text: &mut String, hint: &str) -> bool {
    let label = ui.label(RichText::new(title).size(12.0).color(WEAK)).id;
    let field = TextEdit::singleline(text).hint_text(hint).desired_width(f32::INFINITY).margin(vec2(8.0, 5.0));
    let field = ui.add(field).labelled_by(label);
    field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
}
/// Dasselbe, für alle, die ihm den Fokus geben wollen
pub fn field(ui: &mut Ui, text: &mut String, hint: &str) -> Response {
    let f = Frame::new().fill(WELL).stroke(Stroke::new(1.0, LINE)).corner_radius(5);
    f.inner_margin(Margin { left: 7, right: 4, top: 1, bottom: 1 })
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.label(RichText::new(icons::MAGNIFYING_GLASS).color(FAINT));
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
        })
        .inner
}
/// Pfeil rechts in Auswahlfeldern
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
        ui.painter().rect_filled(r, 4.0, if open { RAISED } else { HOVER });
    }
    let caret = if open { icons::CARET_DOWN } else { icons::CARET_RIGHT };
    let font = FontId::proportional(11.0);
    ui.painter().text(r.left_center() + vec2(8.0, 0.0), Align2::LEFT_CENTER, caret, font, WEAK);
    let wide = r.width() - 34.0;
    let title = cut(ui, title, 13.0, BRIGHT, wide);
    let below = cut(ui, below, 11.0, WEAK, wide);
    ui.painter().galley(r.min + vec2(26.0, 3.0), title, BRIGHT);
    ui.painter().galley(r.min + vec2(26.0, 20.0), below, WEAK);
    resp
}
/// Eine Zeile Text, zu lange endet mit drei Punkten
pub fn cut(ui: &Ui, text: &str, size: f32, color: Color32, width: f32) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::simple_singleline(text.into(), FontId::proportional(size), color);
    job.wrap = TextWrapping::truncate_at_width(width.max(10.0));
    ui.painter().layout_job(job)
}
/// Fläche ohne Inhalt erklärt, was hierher gehört
pub fn empty(ui: &mut Ui, i: &str, title: &str, more: &str) {
    let r = ui.available_rect_before_wrap();
    let p = ui.painter();
    p.text(r.center() - vec2(0.0, 26.0), Align2::CENTER_CENTER, i, FontId::proportional(34.0), EDGE);
    p.text(r.center() + vec2(0.0, 6.0), Align2::CENTER_CENTER, title, FontId::proportional(13.0), WEAK);
    let job = p.layout(more.into(), FontId::proportional(11.5), FAINT, (r.width() - 40.0).max(60.0));
    p.galley(r.center() + vec2(-job.size().x / 2.0, 22.0), job, FAINT);
    ui.allocate_rect(r, Sense::hover()).says(&format!("{title}. {more}"));
}
/// Einen Abschnitt auf- oder zuklappen
pub fn open_section(ui: &mut Ui, title: &str, open: bool) {
    let id = ui.make_persistent_id(("section", title));
    ui.data_mut(|d| d.insert_persisted(id, open));
}
/// Kopf eines Abschnitts, der sich zuklappen lässt. Rückgabe: offen
pub fn section(ui: &mut Ui, title: &str, i: &str, open: bool, right: impl FnOnce(&mut Ui)) -> bool {
    section_as(ui, title, title, i, open, right)
}
/// `key` merkt sich offen und zu, auch wenn sich der Titel ändert
pub fn section_as(ui: &mut Ui, key: &str, title: &str, i: &str, open: bool, right: impl FnOnce(&mut Ui)) -> bool {
    let id = ui.make_persistent_id(("section", key));
    let mut open = ui.data_mut(|d| *d.get_persisted_mut_or(id, open));
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::click());
    resp.named(egui::Role::DisclosureTriangle, title).unfolds(open);
    ui.painter().rect_filled(r, 4.0, if resp.hovered() { HOVER } else { RAISED });
    let caret = if open { icons::CARET_DOWN } else { icons::CARET_RIGHT };
    let p = ui.painter();
    p.text(r.left_center() + vec2(8.0, 0.0), Align2::LEFT_CENTER, caret, FontId::proportional(11.0), WEAK);
    p.text(r.left_center() + vec2(24.0, 0.0), Align2::LEFT_CENTER, i, FontId::proportional(14.0), WEAK);
    let t = egui::WidgetText::from(strong(title).size(12.5)).into_galley(ui, None, 400.0, egui::TextStyle::Body);
    ui.painter().galley(r.left_center() + vec2(46.0, -t.size().y / 2.0), t, BRIGHT);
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
