//! Regler und Zahl in einem: Ziehen ändert den Wert, ein Klick lässt ihn eintippen. Umschalt zieht feiner. Mehrere
//! Dinge mit verschiedenen Werten behalten beim Ziehen ihre Unterschiede.
use super::sum;
use crate::named::Named;
use crate::theme::{self, ROW};
use egui::{Align2, CursorIcon, FontId, Id, Rect, Sense, Stroke, StrokeKind, TextEdit, Ui, pos2, vec2};
use std::sync::Arc;

/// Weg der Maus am Regler und die Werte, bei denen das Ziehen begann
type Held = (f64, Arc<Vec<f64>>);

pub struct Slide<'a> {
    pub lo: f64,
    pub hi: f64,
    /// Unten feiner als oben
    pub log: bool,
    pub unit: &'a str,
}
impl Slide<'_> {
    /// Anteil am Regler, 0 bis 1
    fn share(&self, v: f64) -> f64 {
        let w = self.hi - self.lo;
        let x = ((v - self.lo) / w).max(0.0);
        if self.log { (1.0 + x * K).ln() / (1.0 + K).ln() } else { x }
    }
    fn value(&self, t: f64) -> f64 {
        let w = self.hi - self.lo;
        self.lo + w * if self.log { ((t * (1.0 + K).ln()).exp() - 1.0) / K } else { t }
    }
    /// So viele Stellen, dass ein Bildpunkt Weg noch etwas ändert
    fn round(&self, v: f64) -> f64 {
        let near = if self.log { v.abs().max(self.hi * 1e-5) } else { self.hi - self.lo };
        let step = 10f64.powf((near * 0.003).log10().floor());
        (v / step).round() * step
    }
    /// Wohin ein Wert kommt, wenn der erste von `a` nach `b` geht: um denselben Weg, bei einem Regler, der unten feiner
    /// ist, im selben Verhältnis
    fn follow(&self, v: f64, a: f64, b: f64) -> f64 {
        if v == a {
            return b;
        }
        let new = if self.log && a > 0.0 { v * b / a } else { v + b - a };
        self.round(new.clamp(self.lo.min(v), self.hi.max(v)))
    }
    /// `vals`: ein Wert je Ding. Rückgabe: die neuen
    pub fn ui(&self, ui: &mut Ui, vals: &[f64]) -> Option<Vec<f64>> {
        let v = vals[0];
        let mixed = mixed(vals);
        let id = ui.scope_id().with("slide");
        if let Some(t) = ui.data(|d| d.get_temp::<String>(id)) {
            return self.typed(ui, id, t, vals);
        }
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click_and_drag());
        let shown = if mixed { "—".to_string() } else { format!("{}{}", trim(v), self.unit) };
        resp.named(egui::Role::Slider, "").holds(&shown);
        let r = r.shrink2(vec2(0.0, 1.5));
        let held = id.with("drag");
        let mut out = None;
        if resp.dragged() {
            // Der Weg der Maus zählt, nicht der gerundete Wert, sonst klebt der Regler
            let old = ui.data(|d| d.get_temp::<Held>(held)).filter(|h| h.1.len() == vals.len());
            let (t, from) = old.unwrap_or_else(|| (self.share(v), Arc::new(vals.to_vec())));
            let fine = if ui.input(|i| i.modifiers.shift) { 0.1 } else { 1.0 };
            let t = t + (resp.drag_delta().x / r.width()) as f64 * fine;
            ui.data_mut(|d| d.insert_temp::<Held>(held, (t, from.clone())));
            let new = self.round(self.value(t.clamp(0.0, 1.0)));
            let all = || from.iter().map(|o| self.follow(*o, from[0], new)).collect::<Vec<_>>();
            out = (new != v && resp.drag_delta().x != 0.0).then(all);
        } else {
            ui.data_mut(|d| d.remove::<Held>(held));
        }
        if resp.clicked() {
            ui.data_mut(|d| d.insert_temp(id, if mixed { String::new() } else { trim(v) }));
            ui.data_mut(|d| d.insert_temp(id.with("new"), true));
            ui.memory_mut(|m| m.request_focus(id.with("text")));
        }
        self.paint(ui, r, out.as_deref().unwrap_or(vals), resp.hovered() || resp.dragged());
        resp.on_hover_cursor(CursorIcon::ResizeHorizontal);
        out
    }
    fn paint(&self, ui: &Ui, r: Rect, vals: &[f64], hot: bool) {
        let (g, v, mixed) = (ui.painter(), vals[0], mixed(vals));
        let place = |v: f64| r.left() + r.width() * self.share(v).clamp(0.0, 1.0) as f32;
        g.rect_filled(r, 4.0, theme::WELL);
        if mixed {
            // Jedes Ding ein Strich
            for v in vals.iter().take(200) {
                let x = place(*v).min(r.right() - 1.0).max(r.left() + 1.0);
                g.vline(x, r.shrink(4.0).y_range(), Stroke::new(1.5, theme::ACCENT.gamma_multiply(0.7)));
            }
        } else {
            let x = place(v);
            let bar = r.with_max_x(x);
            let fill = theme::ACCENT_DIM.gamma_multiply(if hot { 0.75 } else { 0.5 });
            g.with_clip_rect(bar.intersect(ui.clip_rect())).rect_filled(r, 4.0, fill);
            if x > r.left() + 1.0 {
                g.vline(x.min(r.right() - 1.0), r.shrink(2.0).y_range(), Stroke::new(1.5, theme::ACCENT));
            }
        }
        g.rect_stroke(r, 4.0, Stroke::new(1.0, if hot { theme::EDGE } else { theme::LINE }), StrokeKind::Inside);
        let text = if mixed {
            let (lo, hi) = vals.iter().fold((v, v), |(a, b), v| (a.min(*v), b.max(*v)));
            format!("{} – {}{}", trim(self.round(lo)), trim(self.round(hi)), self.unit)
        } else {
            format!("{}{}", trim(v), self.unit)
        };
        let at = pos2(r.right() - 7.0, r.center().y);
        g.text(at, Align2::RIGHT_CENTER, text, FontId::proportional(12.0), theme::BRIGHT);
    }
    fn typed(&self, ui: &mut Ui, id: Id, mut t: String, vals: &[f64]) -> Option<Vec<f64>> {
        let edit = TextEdit::singleline(&mut t).id(id.with("text")).margin(vec2(6.0, 2.0));
        let r = ui.add_sized(vec2(ui.available_width(), ROW), edit.align(Align2::RIGHT_CENTER));
        if !r.lost_focus() {
            // Verlangt wurde der Fokus schon im Bild davor, `gained_focus` meldet ihn deshalb nicht mehr
            if ui.data_mut(|d| d.remove_temp::<bool>(id.with("new"))).is_some() {
                select_all(ui, r.id, t.chars().count());
            }
            ui.data_mut(|d| d.insert_temp(id, t));
            return None;
        }
        ui.data_mut(|d| d.remove::<String>(id));
        let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
        // Nur angeklickt und nichts getippt: Sonst ginge verloren, was hinter der vierten Stelle steht
        let same = !mixed(vals) && t == trim(vals[0]);
        if esc || same { None } else { sum::apply(&t, self.unit, vals, ui.ctx().cumulative_pass_nr()) }
    }
}
fn mixed(vals: &[f64]) -> bool {
    vals.iter().any(|v| *v as f32 != vals[0] as f32)
}
/// Verhältnis zwischen dem größten und dem kleinsten Schritt eines logarithmischen Reglers
const K: f64 = 400.0;

fn select_all(ui: &Ui, id: Id, n: usize) {
    use egui::text::{CCursor, CCursorRange};
    if let Some(mut s) = TextEdit::load_state(ui.ctx(), id) {
        s.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(0), CCursor::new(n))));
        s.store(ui.ctx(), id);
    }
}
/// Vier Stellen, ohne Nullen am Ende
pub fn trim(v: f64) -> String {
    let t = format!("{v:.4}");
    let t = t.trim_end_matches('0').trim_end_matches('.');
    if t == "-0" { "0".into() } else { t.into() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_slider_goes_there_and_back() {
        for log in [false, true] {
            let s = Slide { lo: 0.0, hi: 0.3, log, unit: "" };
            for v in [0.0, 0.001, 0.0045, 0.12, 0.3] {
                assert!((s.value(s.share(v)) - v).abs() < 1e-9);
            }
            assert!(!log || s.share(0.0045) > 0.2);
        }
        let s = Slide { lo: 0.0, hi: 10.0, log: false, unit: "" };
        assert_eq!([2.0, 5.0, 9.5].map(|v| s.follow(v, 2.0, 3.0)), [3.0, 6.0, 10.0]);
        let s = Slide { log: true, ..s };
        assert_eq!([1.0, 3.0].map(|v| s.follow(v, 1.0, 2.0)), [2.0, 6.0]);
        assert_eq!((trim(7.0), trim(0.0045), trim(-0.00001)), ("7".into(), "0.0045".into(), "0".into()));
    }
    #[test]
    fn different_values_are_drawn_in_a_panel_without_room() {
        let s = Slide { lo: 0.0, hi: 1.0, log: false, unit: "" };
        for wide in [0.0, 1.0, 40.0] {
            let _ = egui::Context::default().run_ui(egui::RawInput::default(), |ui| {
                s.paint(ui, Rect::from_min_size(pos2(0.0, 0.0), vec2(wide, ROW)), &[0.2, 0.8], false);
            });
        }
    }
}
