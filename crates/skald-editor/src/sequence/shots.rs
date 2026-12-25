//! Die Zeile der Kamera: Einstellungen als Blöcke, darin die Schlüssel der Flüge.
use super::{
    cut::{Cut, Pick, t},
    edit,
    line::{Axis, mark, name, snap},
};
use crate::named::Named;
use crate::{
    editor::Cx,
    theme::{self, icons},
};
use egui::{Align2, Color32, CursorIcon, FontId, Id, Rect, Sense, Stroke, Ui, vec2};
use skald_edit::ThingId;

/// Alle Einstellungen in einer Zeile, darin die Schlüssel der Flüge
pub fn shots(ui: &mut Ui, cx: &mut Cx, c: &Cut, ax: Axis) {
    let (_, r) = ui.allocate_space(vec2(ui.available_width(), 40.0));
    name(ui, r, icons::VIDEO_CAMERA, "Camera", false);
    let area = r.with_min_x(ax.rect.left());
    let base = ui.scope_id();
    for (i, s) in c.shots.iter().enumerate() {
        let b = Rect::from_x_y_ranges(ax.x(s.start)..=ax.x(s.start + s.secs) - 1.0, r.top() + 2.0..=r.bottom() - 3.0);
        let seen = b.intersect(area);
        if seen.width() <= 0.0 {
            continue;
        }
        let on = cx.ed.sequence.pick.is_some_and(|p| p.thing == s.id);
        let id = base.with(("shot", s.id));
        let resp = ui.interact(seen, id, Sense::click());
        let shown = if s.name.is_empty() { (i + 1).to_string() } else { s.name.clone() };
        resp.named(egui::Role::Cell, &format!("Shot {shown}")).on(on).holds(&format!("{} s", s.secs));
        let g = ui.painter_at(area);
        let fill =
            if s.desc.is_err() { theme::BAD.gamma_multiply(0.35) } else { theme::ACCENT_DIM.gamma_multiply(0.45) };
        let fill = if on {
            theme::ACCENT_DIM
        } else if resp.hovered() {
            fill.gamma_multiply(1.4)
        } else {
            fill
        };
        g.rect(b, 4.0, fill, Stroke::new(1.0, theme::EDGE), egui::StrokeKind::Inside);
        let title = if s.name.is_empty() { format!("{}", i + 1) } else { format!("{}  {}", i + 1, s.name) };
        let clip = ui.painter_at(seen.shrink(2.0));
        clip.text(b.left_top() + vec2(6.0, 4.0), Align2::LEFT_TOP, title, FontId::proportional(11.5), theme::BRIGHT);
        if s.tail > 0.0 {
            let dark = Rect::from_x_y_ranges(b.right()..=ax.x(s.end()), b.y_range());
            g.rect_filled(dark, 0.0, Color32::from_black_alpha(170));
        }
        if resp.clicked() {
            cx.ed.sequence.pick = Some(Pick::whole(s.id));
            cx.ed.sequence.time = snap(ui, ax.t(resp.interact_pointer_pos().map_or(b.left(), |m| m.x)));
        }
        resp.context_menu(|ui| shot_menu(ui, cx, c, i));
        edge(ui, cx, c, ax, id, s.id, b);
        for (nr, k) in s.list("key").iter().enumerate() {
            let p = Pick { thing: s.id, list: "key", nr };
            mark(ui, cx, c, ax, area, p, s.start + t(k), b.bottom() - 9.0, "");
        }
    }
}
fn shot_menu(ui: &mut Ui, cx: &mut Cx, c: &Cut, i: usize) {
    let (id, file) = (c.shots[i].id, cx.ed.sequence.file.clone());
    let twice = format!("{}   Duplicate", icons::COPY_SIMPLE);
    if ui.button(twice).clicked() {
        if let Some(n) = cx.ed.edit("Duplicate the shot", |p| p.duplicate(&[id.into()])) {
            cx.ed.sequence.pick = n.first().map(|i| Pick::whole(i.thing));
        }
        ui.close();
    }
    if ui.add_enabled(i > 0, egui::Button::new(format!("{}   Earlier", icons::ARROW_LEFT))).clicked() {
        let before = c.shots[i - 1].id;
        // Hinter die davor heißt: Die davor kommt hinter diese
        cx.ed.edit("Move the shot", |p| p.move_to(&[before], &file, Some(id)));
        ui.close();
    }
    let last = i + 1 == c.shots.len();
    if ui.add_enabled(!last, egui::Button::new(format!("{}   Later", icons::ARROW_RIGHT))).clicked() {
        let next = c.shots[i + 1].id;
        cx.ed.edit("Move the shot", |p| p.move_to(&[id], &file, Some(next)));
        ui.close();
    }
    ui.separator();
    if ui.button(format!("{}   Delete", icons::TRASH)).clicked() {
        cx.ed.edit("Delete the shot", |p| p.delete(&[id.into()]));
        cx.ed.sequence.pick = None;
        ui.close();
    }
}
/// Rechter Rand einer Einstellung: ihre Länge
fn edge(ui: &mut Ui, cx: &mut Cx, c: &Cut, ax: Axis, base: Id, id: ThingId, b: Rect) {
    let r = Rect::from_x_y_ranges(b.right() - 4.0..=b.right() + 3.0, b.y_range()).intersect(ax.rect);
    if r.width() <= 0.0 {
        return;
    }
    let resp = ui.interact(r, base.with("edge"), Sense::drag()).on_hover_cursor(CursorIcon::ResizeHorizontal);
    resp.named(egui::Role::GraphicsSymbol, "End of the shot");
    if resp.hovered() || resp.dragged() {
        ui.painter_at(ax.rect).vline(b.right() - 1.0, b.y_range(), Stroke::new(2.0, theme::ACCENT));
    }
    if let Some(m) = resp.interact_pointer_pos().filter(|_| resp.dragged()) {
        edit::stretch(cx.ed, ui.ctx(), c, id, snap(ui, ax.t(m.x)));
    }
}
