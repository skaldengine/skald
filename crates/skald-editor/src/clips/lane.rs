//! Zeitachse einer Animation: oben die Uhr, Haltungen als Rauten, darunter je Körperteil, wo er sich ändert, und Marker.
use super::{
    Clips, Pick, compare, marks,
    read::{Clip, time},
    round,
};
use crate::named::Named;
use crate::{
    editor::Cx,
    theme::{self, icons},
};
use egui::{Align2, Color32, FontId, Painter, Rect, Sense, Shape, Stroke, Ui, pos2, vec2};
use serde_json::json;

const LEFT: f32 = 108.0;
const HEAD: f32 = 20.0;
const ROW: f32 = 19.0;

/// Zeit und Ort auf der Achse
pub struct Scale {
    left: f32,
    width: f32,
    /// Sekunden über die ganze Breite
    span: f32,
}
impl Scale {
    pub fn x(&self, t: f32) -> f32 {
        self.left + t / self.span * self.width
    }
    pub fn t(&self, x: f32) -> f32 {
        ((x - self.left) / self.width * self.span).clamp(0.0, self.span)
    }
}
pub fn height(c: &Clip) -> f32 {
    HEAD + ROW * (2.0 + if c.motion().is_some() { 0.0 } else { c.parts().len() as f32 })
}
/// `secs`: Dauer der Animation
pub fn ui(ui: &mut Ui, cx: &mut Cx, others: &[Clip], c: &Clip, secs: f32) {
    let all = ui.available_rect_before_wrap();
    let area = all.with_min_x(all.left() + LEFT).shrink2(vec2(10.0, 0.0));
    // Etwas Luft hinter dem Ende, dorthin lassen sich neue Haltungen setzen
    let span = (secs * 1.12).max(0.3);
    let scale = Scale { left: area.left(), width: area.width().max(1.0), span };
    let (x, t_of) = (|t: f32| scale.x(t), |x: f32| scale.t(x));
    let g = ui.painter_at(all);
    let small = FontId::proportional(10.5);
    g.rect_filled(all.with_min_x(all.left() + LEFT), 0.0, theme::WELL);
    g.rect_filled(Rect::from_x_y_ranges(area.left()..=x(secs), all.y_range()), 0.0, Color32::from_white_alpha(6));
    let step = [0.05, 0.1, 0.25, 0.5, 1.0, 2.0, 5.0, 10.0, 30.0].into_iter();
    let step = step.into_iter().find(|s| s / span * area.width() > 46.0).unwrap_or(60.0);
    for i in 0..=(span / step) as i32 {
        let t = i as f32 * step;
        g.vline(x(t), all.y_range(), Stroke::new(1.0, theme::LINE));
        g.text(pos2(x(t) + 3.0, all.top() + HEAD / 2.0), Align2::LEFT_CENTER, round(t), small.clone(), theme::WEAK);
    }
    let row = |i: usize| {
        let top = all.top() + HEAD + i as f32 * ROW;
        Rect::from_x_y_ranges(all.x_range(), top..=top + ROW)
    };
    let name = |i: usize, icon: &str, t: &str| {
        let r = row(i);
        g.hline(r.x_range(), r.top(), Stroke::new(1.0, theme::LINE));
        g.text(r.left_center() + vec2(8.0, 0.0), Align2::LEFT_CENTER, icon, FontId::proportional(12.0), theme::FAINT);
        g.text(r.left_center() + vec2(26.0, 0.0), Align2::LEFT_CENTER, t, FontId::proportional(11.5), theme::TEXT);
    };
    name(0, icons::DIAMOND, if c.motion().is_some() { "Recording" } else { "Poses" });
    name(1, icons::FLAG, "Markers");
    let clock = ui.interact(area.with_max_y(all.top() + HEAD), ui.scope_id().with("clock"), Sense::click_and_drag());
    clock.named(egui::Role::Slider, "Time").holds(&format!("{:.2} s", cx.ed.clips.time));
    if let Some(m) = clock.interact_pointer_pos().filter(|_| clock.dragged() || clock.clicked()) {
        (cx.ed.clips.time, cx.ed.clips.playing) = (t_of(m.x).min(secs), false);
    }
    // Ein Doppelklick auf eine Zeile setzt etwas an diese Stelle
    for (i, list) in ["key", "event"].into_iter().enumerate() {
        let r = row(i).with_min_x(area.left());
        let back = ui.interact(r, ui.scope_id().with(("back", i)), Sense::click());
        back.named(egui::Role::Row, ["Poses", "Markers"][i]);
        if back.double_clicked()
            && let Some(m) = back.interact_pointer_pos()
        {
            add(cx, c, list, snap(ui, t_of(m.x)));
        }
        if i == 1 {
            marks::offer(ui, cx, &back, (c, others), &scale);
            back.on_hover_text_at_pointer("Double click adds one here, right click offers the usual names");
        } else if c.motion().is_none() {
            back.on_hover_text_at_pointer("Double click adds one here");
        }
    }
    if c.motion().is_some() {
        let r = Rect::from_x_y_ranges(area.left()..=x(secs), row(0).y_range()).shrink2(vec2(0.0, 4.0));
        g.rect_filled(r, 3.0, theme::ACCENT_DIM.gamma_multiply(0.5));
    } else {
        for (i, (t, keys)) in c.parts().iter().enumerate() {
            name(i + 2, "", t);
            let y = row(i + 2).center().y;
            let mut last: Option<f32> = None;
            for k in c.keys().iter().filter(|k| keys.iter().any(|n| !k[*n].is_null())) {
                let at = x(time(k));
                if let Some(l) = last {
                    g.hline(l..=at, y, Stroke::new(2.0, theme::ACCENT_DIM.gamma_multiply(0.6)));
                }
                g.circle_filled(pos2(at, y), 3.0, theme::ACCENT_DIM);
                last = Some(at);
            }
        }
    }
    marks::bars(ui, cx, (c, others), &scale, row(1).with_min_x(area.left() - 8.0));
    ghosts(&g, cx, others, &scale, secs, [row(0), row(1)]);
    for (list, i, y) in [("key", c.keys(), 0), ("event", c.events(), 1)] {
        let y = row(y).center().y;
        for (nr, v) in i.iter().enumerate() {
            let p = Pick { list, nr };
            let q = pos2(x(time(v)), y);
            let hit = Rect::from_center_size(q, vec2(13.0, 17.0));
            let resp = ui.interact(hit, ui.scope_id().with(("mark", list, nr)), Sense::click_and_drag());
            let what = v["name"].as_str().unwrap_or(if list == "key" { "Pose" } else { "Marker" });
            resp.named(egui::Role::GraphicsSymbol, what).holds(&format!("{} s", time(v)));
            let on = cx.ed.clips.pick == Some(p);
            let s = if on || resp.hovered() { 6.5 } else { 5.0 };
            let ink = match (on, list) {
                (true, _) => theme::BRIGHT,
                (_, "key") => theme::ACCENT,
                _ => marks::ink(v["name"].as_str().unwrap_or_default()),
            };
            let four = vec![q - vec2(s, 0.0), q - vec2(0.0, s), q + vec2(s, 0.0), q + vec2(0.0, s)];
            g.add(Shape::convex_polygon(four, ink, Stroke::new(1.0, theme::WELL)));
            if let Some(n) = v["name"].as_str() {
                g.text(q + vec2(9.0, 0.0), Align2::LEFT_CENTER, n, small.clone(), theme::WEAK);
            }
            if resp.clicked() || resp.drag_started() {
                let k = &mut cx.ed.clips;
                (k.pick, k.time, k.playing) = (Some(p), time(v).min(secs), false);
            }
            if let Some(m) = resp.interact_pointer_pos().filter(|_| resp.dragged()) {
                shift(ui, cx, c, p, snap(ui, t_of(m.x)));
            }
        }
    }
    let now = x(cx.ed.clips.time);
    g.vline(now, all.y_range(), Stroke::new(1.5, theme::ACCENT));
    let tip = pos2(now, all.top() + HEAD);
    let three = vec![tip, tip - vec2(5.0, 8.0), tip + vec2(5.0, -8.0)];
    g.add(Shape::convex_polygon(three, theme::ACCENT, Stroke::NONE));
}
/// Haltungen und Marker der Animation, mit der verglichen wird, blass am unteren Rand der Zeilen
fn ghosts(g: &Painter, cx: &Cx, all: &[Clip], s: &Scale, secs: f32, rows: [Rect; 2]) {
    let Some((o, long, _)) = compare::other(cx, all, (secs, 0.0)) else { return };
    let share = cx.ed.clips.other.as_ref().is_some_and(|o| o.share);
    for (list, r) in [o.keys(), o.events()].into_iter().zip(rows) {
        for t in list.iter().map(time) {
            let t = if share { t / long.max(1e-3) * secs } else { t };
            let x = s.x(t);
            g.vline(x, r.bottom() - 6.0..=r.bottom() - 1.0, Stroke::new(2.0, compare::INK));
        }
    }
}
/// Auf Hundertstel, mit Alt frei
pub fn snap(ui: &Ui, t: f32) -> f32 {
    if ui.input(|i| i.modifiers.alt) { t } else { (t * 100.0).round() / 100.0 }
}
/// Ein Schlüssel bleibt zwischen seinen Nachbarn, der erste bleibt bei 0
fn shift(ui: &Ui, cx: &mut Cx, c: &Clip, p: Pick, t: f32) {
    let all = if p.list == "key" { c.keys() } else { c.events() };
    let lo = p.nr.checked_sub(1).map_or(0.0, |i| time(&all[i]) + 0.01);
    let hi = all.get(p.nr + 1).map_or(600.0, |k| time(k) - 0.01);
    if p.list == "key" && p.nr == 0 || lo > hi {
        return;
    }
    let (t, path) = (t.clamp(lo, hi), format!("{}.{}.t", p.list, p.nr));
    cx.ed.step(ui.ctx(), "Move in time", |k| k.set(c.thing, &path, round(t)));
    cx.ed.clips.time = t;
}
pub fn add(cx: &mut Cx, c: &Clip, list: &'static str, t: f32) {
    let (nr, v) = if list == "event" {
        let nr = c.events().iter().take_while(|e| time(e) <= t).count();
        (nr, json!({ "t": round(t), "name": "mark" }))
    } else if c.motion().is_none() {
        c.between(t)
    } else {
        return;
    };
    let label = if list == "event" { "Add a marker" } else { "Add a pose" };
    if cx.ed.edit(label, |p| p.insert_item(c.thing, list, nr, v)).is_some() {
        let k: &mut Clips = &mut cx.ed.clips;
        (k.pick, k.time) = (Some(Pick { list, nr }), t);
    }
}
