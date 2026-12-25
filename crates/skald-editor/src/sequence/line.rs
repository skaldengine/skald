//! Die Zeitachse: oben die Uhr, darunter Einstellungen und Spuren mit ihren Schlüsseln.
use super::{
    add,
    cut::{Cut, Pick},
    edit,
    rows::{Row, rows},
    shots::shots,
};
use crate::named::Named;
use crate::{
    editor::Cx,
    theme::{self, widgets},
};
use egui::{Align2, FontId, Painter, Rect, Response, Sense, Shape, Stroke, Ui, pos2, vec2};

const LEFT: f32 = 170.0;
const ROW: f32 = 25.0;
const HEAD: f32 = 21.0;

/// Umrechnung zwischen Sekunden und Punkten
#[derive(Clone, Copy)]
pub struct Axis {
    pub rect: Rect,
    pub zoom: f32,
    pub from: f32,
}
impl Axis {
    pub fn x(&self, t: f32) -> f32 {
        self.rect.left() + 8.0 + (t - self.from) * self.zoom
    }
    pub fn t(&self, x: f32) -> f32 {
        self.from + (x - self.rect.left() - 8.0) / self.zoom
    }
}

pub fn ui(ui: &mut Ui, cx: &mut Cx, c: &Cut) {
    let all = ui.available_rect_before_wrap();
    let area = all.with_min_x(all.left() + LEFT);
    let ax = view(ui, cx, c, area);
    let g = ui.painter_at(all);
    g.rect_filled(area, 0.0, theme::WELL);
    clock(ui, cx, c, ax);
    let rows = rows(c);
    let body = all.with_min_y(all.top() + HEAD);
    ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
        ui.set_clip_rect(body);
        egui::ScrollArea::vertical().auto_shrink(false).id_salt("rows").show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            shots(ui, cx, c, ax);
            for r in &rows {
                row(ui, cx, c, ax, r);
            }
            ui.add_space(12.0);
        });
    });
    // Die Zeit liegt über allem
    let x = ax.x(cx.ed.sequence.time);
    if area.x_range().contains(x) {
        g.vline(x, area.y_range(), Stroke::new(1.5, theme::ACCENT));
        let tip = pos2(x, area.top() + HEAD);
        g.add(Shape::convex_polygon(
            vec![tip, tip - vec2(5.0, 8.0), tip + vec2(5.0, -8.0)],
            theme::ACCENT,
            Stroke::NONE,
        ));
    }
}
/// Ausschnitt: Rad zoomt um die Maus, mit Umschalt oder waagrecht schiebt es
fn view(ui: &Ui, cx: &mut Cx, c: &Cut, area: Rect) -> Axis {
    let s = &mut cx.ed.sequence;
    let fit = (area.width() - 40.0).max(50.0) / c.secs.max(1.0);
    if s.zoom <= 0.0 {
        (s.zoom, s.left) = (fit, 0.0);
    }
    let mut ax = Axis { rect: area, zoom: s.zoom, from: s.left };
    let over = ui.rect_contains_pointer(area);
    let (wheel, ctrl, m, mid, by) = ui.input(|i| {
        let mid = i.pointer.middle_down();
        (i.smooth_scroll_delta(), i.modifiers.command, i.pointer.hover_pos(), mid, i.pointer.delta().x)
    });
    if let Some(m) = m.filter(|_| over) {
        let zoom = i_zoom(ui) * if ctrl { (wheel.y * 0.004).exp() } else { 1.0 };
        if zoom != 1.0 {
            let t = ax.t(m.x);
            s.zoom = (s.zoom * zoom).clamp(fit * 0.5, fit.max(2000.0));
            s.left += t - (s.left + (m.x - area.left() - 8.0) / s.zoom);
        }
        s.left -= (wheel.x + if mid { by } else { 0.0 }) / s.zoom;
    }
    // Beim Abspielen läuft der Ausschnitt mit
    if s.playing && s.time > ax.t(area.right() - 20.0) {
        s.left = s.time;
    }
    s.left = s.left.clamp(0.0, c.secs.max(0.0));
    (ax.zoom, ax.from) = (s.zoom, s.left);
    ax
}
fn i_zoom(ui: &Ui) -> f32 {
    ui.input(|i| i.zoom_delta())
}
fn clock(ui: &mut Ui, cx: &mut Cx, c: &Cut, ax: Axis) {
    let r = ax.rect.with_max_y(ax.rect.top() + HEAD);
    let g = ui.painter_at(r);
    g.rect_filled(r, 0.0, theme::RAISED);
    // Zahlen mindestens 60 Punkte auseinander
    let step =
        [0.1, 0.25, 0.5, 1.0, 2.0, 5.0, 10.0, 30.0, 60.0].into_iter().find(|s| s * ax.zoom > 60.0).unwrap_or(120.0);
    let first = (ax.from / step).floor() as i32;
    for i in first..first + (r.width() / ax.zoom / step) as i32 + 2 {
        let t = i as f32 * step;
        if t < 0.0 {
            continue;
        }
        g.vline(ax.x(t), r.y_range(), Stroke::new(1.0, theme::LINE));
        let text = format!("{t}");
        g.text(pos2(ax.x(t) + 3.0, r.center().y), Align2::LEFT_CENTER, text, FontId::proportional(10.5), theme::WEAK);
    }
    let resp = ui.interact(r, ui.scope_id().with("clock"), Sense::click_and_drag());
    resp.named(egui::Role::Slider, "Time").holds(&format!("{:.2} s", cx.ed.sequence.time));
    if let Some(m) = resp.interact_pointer_pos().filter(|_| resp.dragged() || resp.clicked()) {
        cx.ed.sequence.time = snap(ui, ax.t(m.x)).clamp(0.0, c.secs);
        cx.ed.sequence.playing = false;
    }
}
/// Auf Zwanzigstel einer Sekunde, mit Alt frei
pub fn snap(ui: &Ui, t: f32) -> f32 {
    if ui.input(|i| i.modifiers.alt) { t } else { (t * 20.0).round() / 20.0 }
}

pub fn name(ui: &mut Ui, r: Rect, icon: &str, title: &str, on: bool) -> Response {
    let left = r.with_max_x(r.left() + LEFT);
    let resp = ui.interact(left, ui.scope_id().with(("name", title, r.top() as i32)), Sense::click());
    resp.named(egui::Role::Row, title).on(on);
    let g = ui.painter_at(left);
    let fill = if on {
        theme::SELECT
    } else if resp.hovered() {
        theme::HOVER
    } else {
        theme::PANEL
    };
    g.rect_filled(left, 0.0, fill);
    g.text(left.left_center() + vec2(10.0, 0.0), Align2::LEFT_CENTER, icon, FontId::proportional(13.0), theme::WEAK);
    let t = widgets::cut(ui, title, 12.0, theme::BRIGHT, LEFT - 36.0);
    g.galley(left.left_center() + vec2(30.0, -t.size().y / 2.0), t, theme::BRIGHT);
    ui.painter().hline(r.x_range(), r.bottom() - 0.5, Stroke::new(1.0, theme::LINE));
    resp
}
/// Raute auf der Zeitachse: Klick wählt, Ziehen verschiebt
#[allow(clippy::too_many_arguments)]
pub fn mark(ui: &mut Ui, cx: &mut Cx, c: &Cut, ax: Axis, area: Rect, p: Pick, at: f32, y: f32, tip: &str) {
    let q = pos2(ax.x(at), y);
    if !area.expand(8.0).contains(q) {
        return;
    }
    let r = Rect::from_center_size(q, vec2(13.0, 15.0));
    let resp = ui.interact(r, ui.scope_id().with(("mark", p)), Sense::click_and_drag());
    let on = cx.ed.sequence.pick == Some(p);
    resp.named(egui::Role::GraphicsSymbol, if tip.is_empty() { "Key" } else { tip }).on(on).holds(&format!("{at} s"));
    let s = if on || resp.hovered() { 6.0 } else { 5.0 };
    let ink = if on { theme::BRIGHT } else { theme::ACCENT };
    let four = vec![q - vec2(s, 0.0), q - vec2(0.0, s), q + vec2(s, 0.0), q + vec2(0.0, s)];
    ui.painter_at(area.expand(6.0)).add(Shape::convex_polygon(four, ink, Stroke::new(1.0, theme::WELL)));
    if resp.clicked() {
        cx.ed.sequence.pick = Some(p);
        cx.ed.sequence.time = at.min(c.secs);
    }
    if resp.drag_started() {
        cx.ed.sequence.pick = Some(p);
    }
    if let Some(m) = resp.interact_pointer_pos().filter(|_| resp.dragged()) {
        let to = snap(ui, ax.t(m.x));
        edit::shift(cx.ed, ui.ctx(), c, p, to);
    }
    if !tip.is_empty() {
        resp.on_hover_text(tip);
    }
}
fn row(ui: &mut Ui, cx: &mut Cx, c: &Cut, ax: Axis, r: &Row) {
    let (_, all) = ui.allocate_space(vec2(ui.available_width(), ROW));
    let on = r.thing.is_some() && r.thing == cx.ed.sequence.pick.map(|p| p.thing);
    if name(ui, all, r.icon, &r.title, on).clicked()
        && let Some(id) = r.thing
    {
        cx.ed.sequence.pick = Some(Pick::whole(id));
    }
    let area = all.with_min_x(ax.rect.left());
    let g = ui.painter_at(area);
    r.curves.iter().for_each(|k| curve(&g, ax, area, k));
    let back = ui.interact(area, ui.scope_id().with(("row", all.top() as i32)), Sense::click());
    back.named(egui::Role::Row, &format!("Keys of {}", r.title));
    let here = back.interact_pointer_pos().map(|m| snap(ui, ax.t(m.x)).max(0.0));
    if back.double_clicked()
        && let Some(at) = here
    {
        // In Zeilen der Einstellungen zählt die, über der die Maus steht
        let thing = r.thing.or(c.at(at).map(|i| c.shots[i].id));
        thing.into_iter().for_each(|id| add::key(cx.ed, c, id, r.list, at));
    }
    back.on_hover_text_at_pointer("Double click adds a key");
    for (p, at, label, secs) in &r.marks {
        let x = ax.x(*at);
        if *secs > 0.0 {
            let bar = Rect::from_x_y_ranges(x..=ax.x(at + secs), area.top() + 5.0..=area.bottom() - 6.0);
            g.rect_filled(bar, 3.0, theme::ACCENT_DIM.gamma_multiply(0.4));
        }
        g.text(pos2(x + 9.0, area.center().y), Align2::LEFT_CENTER, label, FontId::proportional(11.0), theme::WEAK);
        mark(ui, cx, c, ax, area, *p, *at, area.center().y, label);
    }
}
fn curve(g: &Painter, ax: Axis, r: Rect, k: &[[f32; 2]]) {
    let (lo, hi) = k.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p[1]), a.1.max(p[1])));
    let y = |v: f32| r.bottom() - 5.0 - (v - lo) / (hi - lo).max(1e-6) * (r.height() - 9.0);
    let line: Vec<_> = k.iter().map(|p| pos2(ax.x(p[0]), y(p[1]))).collect();
    g.add(Shape::line(line, Stroke::new(1.3, theme::ACCENT.gamma_multiply(0.55))));
}
