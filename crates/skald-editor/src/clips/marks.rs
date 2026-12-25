//! Marker auf der Zeitachse: das Fenster, in dem die Klinge trifft, als Balken, und ein Menü mit den üblichen Namen.
use super::{
    Pick,
    lane::{Scale, snap},
    read::{Clip, time},
    round,
};
use crate::named::Named;
use crate::{
    editor::Cx,
    theme::{self, icons},
};
use egui::{Color32, Rect, Response, RichText, Sense, Stroke, StrokeKind, Ui, vec2};
use serde_json::json;

/// Name, Symbol und was der Kampf daraus macht. Alle anderen Namen kennt nur das Spiel
pub const KNOWN: &[(&str, &str, &str)] = &[
    ("an", icons::SWORD, "The blade does damage from here"),
    ("aus", icons::SHIELD, "The blade stops doing damage"),
    ("frei", icons::LOCK_OPEN, "The next action may begin"),
    ("drehen_aus", icons::CROSSHAIR, "Stops turning towards the target"),
    ("step", icons::FOOTPRINTS, "A foot comes down. The script of the game plays the sound"),
    ("sound", icons::SPEAKER_HIGH, "A sound begins. The number can say which one"),
];
pub fn ink(name: &str) -> Color32 {
    match name {
        "an" | "aus" => theme::BAD,
        "frei" => theme::GOOD,
        _ => theme::CODE,
    }
}
/// Von `an` bis `aus`
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window {
    pub from: f32,
    pub to: f32,
    /// Nummern der beiden Marker
    pub marks: (usize, usize),
}
pub fn windows(c: &Clip) -> Vec<Window> {
    let mut out = vec![];
    let mut open: Option<(usize, f32)> = None;
    for (i, e) in c.events().iter().enumerate() {
        match e["name"].as_str() {
            Some("an") if open.is_none() => open = Some((i, time(e))),
            Some("aus") => {
                if let Some((k, from)) = open.take() {
                    out.push(Window { from, to: time(e), marks: (k, i) });
                }
            }
            _ => {}
        }
    }
    out
}
/// Balken von `an` bis `aus`. Ziehen verschiebt beide Enden, die Rauten darauf nur eines
pub fn bars(ui: &mut Ui, cx: &mut Cx, (c, all): (&Clip, &[Clip]), s: &Scale, row: Rect) {
    for (i, w) in windows(c).into_iter().enumerate() {
        let r = Rect::from_x_y_ranges(s.x(w.from)..=s.x(w.to), row.y_range()).shrink2(vec2(0.0, 3.5));
        let id = ui.scope_id().with(("window", i));
        let resp = ui.interact(r, id, Sense::click_and_drag());
        resp.named(egui::Role::GraphicsSymbol, "From on to off").holds(&format!("{} s to {} s", w.from, w.to));
        offer(ui, cx, &resp, (c, all), s);
        let lit = resp.hovered() || resp.dragged();
        let g = ui.painter_at(row);
        g.rect(
            r,
            3.0,
            theme::BAD.gamma_multiply(if lit { 0.45 } else { 0.28 }),
            Stroke::new(1.0, theme::BAD.gamma_multiply(0.7)),
            StrokeKind::Inside,
        );
        // Wo die Maus zufasste, bleibt sie
        if let Some(m) = resp.interact_pointer_pos() {
            if resp.drag_started() {
                ui.data_mut(|d| d.insert_temp(id, m.x - s.x(w.from)));
                cx.ed.clips.playing = false;
            }
            if resp.dragged() {
                let off: f32 = ui.data(|d| d.get_temp(id)).unwrap_or(0.0);
                slide(ui, cx, c, w.marks, snap(ui, s.t(m.x - off)) - w.from);
            }
            if resp.clicked() {
                (cx.ed.clips.time, cx.ed.clips.playing) = (s.t(m.x), false);
            }
        }
        let tip = format!("The blade hits for {:.2} s. Drag to move it, drag an end to change it", w.to - w.from);
        resp.on_hover_text(tip);
    }
}
/// Marker `a` bis `b` zusammen verschieben, ohne die Nachbarn zu überholen
fn slide(ui: &Ui, cx: &mut Cx, c: &Clip, (a, b): (usize, usize), by: f32) {
    let all = c.events();
    let lo = a.checked_sub(1).map_or(0.0, |i| time(&all[i]) + 0.01) - time(&all[a]);
    let hi = all.get(b + 1).map_or(cx.ed.clips.whole, |e| time(e) - 0.01) - time(&all[b]);
    if lo > hi {
        return;
    }
    let by = by.clamp(lo, hi);
    if by.abs() < 1e-4 {
        return;
    }
    cx.ed.step(ui.ctx(), "Move the hit window", |p| {
        (a..=b).try_for_each(|i| p.set(c.thing, &format!("event.{i}.t"), round(time(&all[i]) + by)))
    });
}
/// Rechte Maustaste auf der Zeile. Das Menü bleibt bei der Stelle, an der es aufging
pub fn offer(ui: &Ui, cx: &mut Cx, r: &Response, (c, all): (&Clip, &[Clip]), s: &Scale) {
    let id = r.id.with("at");
    if r.secondary_clicked()
        && let Some(m) = r.interact_pointer_pos()
    {
        let t = snap(ui, s.t(m.x)).min(cx.ed.clips.whole);
        ui.data_mut(|d| d.insert_temp(id, t));
    }
    r.context_menu(|ui| {
        let t: f32 = ui.data(|d| d.get_temp(id)).unwrap_or(0.0);
        menu(ui, cx, c, all, t);
    });
}
/// Einen Marker mit einem üblichen Namen setzen, oder mit einem, den die Datei schon kennt
fn menu(ui: &mut Ui, cx: &mut Cx, c: &Clip, all: &[Clip], t: f32) {
    ui.label(theme::small(format!("Marker at {t:.2} s")));
    let known = KNOWN.iter().map(|(n, i, tip)| (n.to_string(), *i, *tip));
    let mut own: Vec<String> =
        all.iter().flat_map(|c| c.events()).filter_map(|e| Some(e["name"].as_str()?.into())).collect();
    own.sort();
    own.dedup();
    own.retain(|n| KNOWN.iter().all(|k| k.0 != n));
    let own = own.into_iter().map(|n| (n, icons::FLAG, "Already used in this file"));
    let all: Vec<_> = known.chain(own).collect();
    egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
        for (n, i, tip) in all {
            if ui.button(RichText::new(format!("{i}  {n}"))).on_hover_text(tip).clicked() {
                add(cx, c, &n, t);
                ui.close();
            }
        }
    });
}
fn add(cx: &mut Cx, c: &Clip, name: &str, t: f32) {
    let nr = c.events().iter().take_while(|e| time(e) <= t).count();
    let v = json!({ "t": round(t), "name": name });
    if cx.ed.edit("Add a marker", |p| p.insert_item(c.thing, "event", nr, v)).is_some() {
        (cx.ed.clips.pick, cx.ed.clips.time) = (Some(Pick { list: "event", nr }), t);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_edit::ThingId;

    #[test]
    fn a_window_reaches_from_an_to_the_next_aus() {
        let e = |t: f32, n: &str| json!({ "t": t, "name": n });
        let v = json!({ "event": [e(0.0, "aus"), e(0.25, "an"), e(0.5, "frei"), e(0.75, "aus"), e(1.0, "an")] });
        let c = Clip { beast: false, name: "x".into(), thing: ThingId(1), v, start: json!({}) };
        assert_eq!(windows(&c), [Window { from: 0.25, to: 0.75, marks: (1, 3) }]);
    }
}
