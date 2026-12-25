//! Zeitachse einer Bewegung aus Knochen: Ereignisse und je Knochen, wann er sich dreht, verschiebt und streckt.
use super::{
    keys,
    read::{Doc, Piece, Sort},
    stage,
};
use crate::named::Named;
use crate::{
    data::quoted,
    editor::Cx,
    inspector::value::tidy,
    theme::{self, icons},
};
use egui::{Align2, Color32, FontId, Painter, Rect, Response, Sense, Shape, Stroke, Ui, pos2, vec2};
use skald_core::{
    flat::Drawn,
    scene::flat2d::puppet::{Local, Puppet},
};
use skald_edit::{Value, json};

const LEFT: f32 = 118.0;
const HEAD: f32 = 20.0;
const ROW: f32 = 18.0;

/// Eine Liste von Schlüsseln im Text
struct Row {
    /// `turn`, `move`, `grow`, `show` oder `events`
    table: &'static str,
    /// Knochen oder Teil, leer bei Ereignissen
    of: String,
    keys: Vec<Value>,
}
impl Row {
    fn path(&self) -> String {
        if self.of.is_empty() { self.table.into() } else { format!("{}.{}", self.table, quoted(&self.of)) }
    }
    fn icon(&self) -> &'static str {
        match self.table {
            "events" => icons::FLAG,
            "turn" => icons::ARROW_COUNTER_CLOCKWISE,
            "move" => icons::ARROWS_OUT_CARDINAL,
            "grow" => icons::CORNERS_OUT,
            _ => icons::IMAGE,
        }
    }
}
/// Ereignisse stehen immer da, damit man das erste setzen kann. Danach Knochen für Knochen
fn rows(v: &Value, p: &Puppet) -> Vec<Row> {
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let mut out = vec![Row { table: "events", of: String::new(), keys: list(&v["events"]) }];
    for b in &p.bones {
        for table in ["turn", "move", "grow"] {
            let keys = list(&v[table][&b.name]);
            if !keys.is_empty() {
                out.push(Row { table, of: b.name.clone(), keys });
            }
        }
    }
    let show = v["show"].as_object().into_iter().flatten();
    out.extend(show.map(|(k, v)| Row { table: "show", of: k.clone(), keys: list(v) }));
    out
}
/// So hoch wird sie höchstens, darüber lässt sie sich rollen
pub fn height(doc: &Doc, name: &str) -> f32 {
    let n = doc.desc.motion.get(name).map_or(0, |m| m.turn.len() + m.shift.len() + m.grow.len() + m.show.len());
    HEAD + ROW * (n as f32 + 1.0) + 6.0
}
pub fn ui(ui: &mut Ui, cx: &mut Cx, doc: &Doc, d: &Drawn, q: &Piece) {
    let (Some(p), Some(m)) = (&d.sheet.puppet, doc.desc.motion.get(&q.name)) else { return };
    let v = cx.ed.docs.p.get(q.id, &q.at).unwrap_or_default();
    let (rows, secs) = (rows(&v, p), m.secs.max(0.01));
    let size = vec2(ui.available_width(), HEAD + ROW * rows.len() as f32 + 6.0);
    let (all, _) = ui.allocate_exact_size(size, Sense::hover());
    let area = all.with_min_x(all.left() + LEFT).shrink2(vec2(10.0, 0.0));
    let x = |t: f32| area.left() + t / secs * area.width();
    let t_of = |x: f32| ((x - area.left()) / area.width() * secs).clamp(0.0, secs);
    let g = ui.painter_at(all);
    g.rect_filled(all.with_min_x(all.left() + LEFT), 0.0, theme::WELL);
    clock(&g, all, secs, &x);
    let top = Rect::from_x_y_ranges(area.x_range(), all.top()..=all.top() + HEAD);
    let r = ui.interact(top, ui.scope_id().with("clock"), Sense::click_and_drag());
    r.named(egui::Role::Slider, "Time").holds(&format!("{:.2} s", cx.ed.flat.figs.run.time()));
    if let Some(m) = r.interact_pointer_pos().filter(|_| r.dragged() || r.clicked()) {
        cx.ed.flat.figs.run.hold(t_of(m.x));
    }
    for (i, row) in rows.iter().enumerate() {
        let y = all.top() + HEAD + i as f32 * ROW;
        let line = Rect::from_x_y_ranges(all.x_range(), y..=y + ROW);
        title(ui, cx, &g, row, line);
        let back = ui.interact(line.with_min_x(area.left()), ui.scope_id().with(("back", row.path())), Sense::click());
        back.named(egui::Role::Row, &format!("Keys of {}", row.path()));
        if let Some(m) = back.interact_pointer_pos().filter(|_| back.double_clicked()) {
            add(cx, q, row, p, d, t_of(m.x));
        }
        back.on_hover_text_at_pointer("Double click adds a key here");
        let mut last: Option<f32> = None;
        for k in row.keys.iter().filter(|_| !row.of.is_empty()) {
            let at = x(keys::time(k));
            if let Some(l) = last {
                g.hline(l..=at, line.center().y, Stroke::new(2.0, theme::ACCENT_DIM.gamma_multiply(0.6)));
            }
            last = Some(at);
        }
        for nr in 0..row.keys.len() {
            key(ui, cx, q, row, nr, (&g, line, secs, &x, &t_of));
        }
    }
    let now = x(cx.ed.flat.figs.run.time().min(secs));
    g.vline(now, all.y_range(), Stroke::new(1.5, theme::ACCENT));
    let tip = pos2(now, all.top() + HEAD);
    let three = vec![tip, tip - vec2(5.0, 8.0), tip + vec2(5.0, -8.0)];
    g.add(Shape::convex_polygon(three, theme::ACCENT, Stroke::NONE));
}
fn clock(g: &Painter, all: Rect, secs: f32, x: &dyn Fn(f32) -> f32) {
    let wide = x(secs) - x(0.0);
    let steps = [0.05, 0.1, 0.25, 0.5, 1.0, 2.0, 5.0, 10.0];
    let step = steps.into_iter().find(|s| s / secs * wide > 42.0).unwrap_or(30.0);
    for i in 0..=(secs / step + 1e-3) as i32 {
        let t = i as f32 * step;
        g.vline(x(t), all.y_range(), Stroke::new(1.0, theme::LINE));
        let text = format!("{}", keys::round(t));
        let at = pos2(x(t) + 3.0, all.top() + HEAD / 2.0);
        g.text(at, Align2::LEFT_CENTER, text, FontId::proportional(10.5), theme::WEAK);
    }
}
/// Name der Zeile, ein Klick wählt den Knochen
fn title(ui: &Ui, cx: &mut Cx, g: &Painter, row: &Row, line: Rect) {
    g.hline(line.x_range(), line.top(), Stroke::new(1.0, theme::LINE));
    let r = line.with_max_x(line.left() + LEFT);
    let resp = ui.interact(r, ui.scope_id().with(("row", row.path())), Sense::click());
    let sort = if row.table == "show" { Sort::Part } else { Sort::Bone };
    let on = !row.of.is_empty() && cx.ed.flat.figs.pick.as_ref().is_some_and(|k| k.0 == sort && k.1 == row.of);
    resp.named(egui::Role::Row, if row.of.is_empty() { "Events" } else { &row.of }).on(on);
    let back = match (on, resp.hovered()) {
        (true, _) => theme::SELECT,
        (_, true) => theme::HOVER,
        _ => Color32::TRANSPARENT,
    };
    g.rect_filled(r, 0.0, back);
    let at = r.left_center() + vec2(8.0, 0.0);
    g.text(at, Align2::LEFT_CENTER, row.icon(), FontId::proportional(12.0), theme::FAINT);
    let text = if row.of.is_empty() { "Events" } else { row.of.as_str() };
    let t = crate::theme::widgets::cut(ui, text, 11.5, theme::TEXT, LEFT - 34.0);
    g.galley(at + vec2(18.0, -t.size().y / 2.0), t, theme::TEXT);
    if resp.clicked() && !row.of.is_empty() {
        stage::choose(cx, sort, &row.of);
    }
    let tip = match row.table {
        "events" => "Scripts hear these with events of the thing",
        "turn" => "Degrees against the standing figure",
        "move" => "Points to the right and up",
        "grow" => "Width and height, 1 is as painted",
        _ => "Another picture for this part, by the name of the part it belongs to",
    };
    resp.on_hover_text(tip);
}
/// Platz auf der Achse: Malfläche, Zeile, Länge, und zwischen Sekunde und Ort hin und her
type Line<'a> = (&'a Painter, Rect, f32, &'a dyn Fn(f32) -> f32, &'a dyn Fn(f32) -> f32);
fn key(ui: &Ui, cx: &mut Cx, q: &Piece, row: &Row, nr: usize, (g, line, secs, x, t_of): Line) {
    let (k, t) = (&row.keys[nr], keys::time(&row.keys[nr]));
    let at = pos2(x(t), line.center().y);
    let hit = Rect::from_center_size(at, vec2(12.0, ROW));
    let r = ui.interact(hit, ui.scope_id().with(("key", row.path(), nr)), Sense::click_and_drag());
    r.named(egui::Role::GraphicsSymbol, &format!("Key of {}", row.path())).holds(&format!("{t} s"));
    let s = if r.hovered() || r.dragged() { 6.0 } else { 4.5 };
    let ink = if row.of.is_empty() { theme::CODE } else { theme::ACCENT };
    let four = vec![at - vec2(s, 0.0), at - vec2(0.0, s), at + vec2(s, 0.0), at + vec2(0.0, s)];
    g.add(Shape::convex_polygon(four, ink, Stroke::new(1.0, theme::WELL)));
    if let Some(n) = k[1].as_str() {
        g.text(at + vec2(8.0, 0.0), Align2::LEFT_CENTER, n, FontId::proportional(10.5), theme::WEAK);
    }
    if r.clicked() || r.drag_started() {
        cx.ed.flat.figs.run.hold(t);
        if !row.of.is_empty() {
            stage::choose(cx, if row.table == "show" { Sort::Part } else { Sort::Bone }, &row.of);
        }
    }
    drag(ui, cx, q, row, nr, &r, secs, t_of);
    r.context_menu(|ui| {
        if ui.button(format!("{}  Delete this key", icons::TRASH)).clicked() {
            remove(cx, q, row, nr);
            ui.close();
        }
    });
    let v: Vec<String> = k.as_array().into_iter().flatten().skip(1).map(Value::to_string).collect();
    r.on_hover_text(format!("{} at {} s. Drag moves it in time", v.join(", "), tidy(t as f64)));
}
#[allow(clippy::too_many_arguments)]
fn drag(ui: &Ui, cx: &mut Cx, q: &Piece, row: &Row, nr: usize, r: &Response, secs: f32, t_of: &dyn Fn(f32) -> f32) {
    let Some(m) = r.interact_pointer_pos().filter(|_| r.dragged()) else { return };
    let t = if ui.input(|i| i.modifiers.alt) { t_of(m.x) } else { keys::round(t_of(m.x)) };
    if let Some(new) = keys::moved(&row.keys, nr, t, secs) {
        let at = keys::time(&new[nr]);
        cx.ed.step(ui.ctx(), "Move a key in time", |p| p.set(q.id, &q.path(&row.path()), json!(new)));
        cx.ed.flat.figs.run.hold(at);
    }
}
fn remove(cx: &mut Cx, q: &Piece, row: &Row, nr: usize) {
    let mut keys = row.keys.clone();
    keys.remove(nr);
    let new = if keys.is_empty() { Value::Null } else { json!(keys) };
    cx.ed.edit("Delete a key", |p| p.set(q.id, &q.path(&row.path()), new));
}
/// Ein Schlüssel mit dem, was die Bewegung dort ohnehin schon zeigt
fn add(cx: &mut Cx, q: &Piece, row: &Row, p: &Puppet, d: &Drawn, t: f32) {
    let t = keys::round(t);
    if row.keys.iter().any(|k| (keys::time(k) - t).abs() < keys::NEAR) {
        return;
    }
    let mut all = vec![Local::default(); p.bones.len()];
    if let Some(m) = d.sheet.clip(&q.name).and_then(|i| p.motions.get(i)) {
        m.apply(t, 1.0, &mut all);
    }
    let l = p.bone(&row.of).map_or(Local::default(), |i| all[i]);
    let n = |v: f32| tidy(((v * 100.0).round() / 100.0) as f64);
    let at = tidy(t as f64);
    let v = match row.table {
        "turn" => json!([at, n(l.turn.to_degrees())]),
        "move" => json!([at, n(l.shift.x), n(l.shift.y)]),
        "grow" => json!([at, n(l.grow.x), n(l.grow.y)]),
        "show" => json!([at, row.of]),
        _ => json!([at, "mark"]),
    };
    let mut keys = row.keys.clone();
    keys.insert(keys.partition_point(|k| keys::time(k) < t), v);
    if cx.ed.edit("Add a key", |p| p.set(q.id, &q.path(&row.path()), json!(keys))).is_some() {
        cx.ed.flat.figs.run.hold(t);
    }
}

#[cfg(test)]
mod tests {
    use super::{super::read::tests::open, *};
    use skald_core::scene::flat2d::{Paper, Sheet};
    #[test]
    fn events_come_first_and_every_track_has_a_row() {
        let (p, d) = open("knochen/knight");
        let paper = Paper::new(1024, 1024);
        let s = Sheet::build("knight", &d.desc, [Some(paper), None, None], None).unwrap();
        let q = d.find(Sort::Motion, "walk").unwrap();
        let all = rows(&p.get(q.id, &q.at).unwrap(), s.puppet.as_ref().unwrap());
        assert_eq!((all[0].table, all[0].keys.len()), ("events", 2));
        let m = &d.desc.motion["walk"];
        assert_eq!(all.len(), 1 + m.turn.len() + m.shift.len() + m.grow.len() + m.show.len());
        assert!(all.iter().any(|r| r.path() == "turn.thigh_r"));
    }
}
