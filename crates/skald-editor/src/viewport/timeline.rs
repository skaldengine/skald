//! Zeitleiste unter dem laufenden Spiel: sehen, wie lange es läuft, zurück an jede Stelle und von dort weiter.
use crate::named::Named;
use crate::{
    action,
    editor::{Ask, Cx},
    play::Mode,
    theme::{self, icons, widgets},
};
use egui::{Align, Align2, CursorIcon, FontId, Layout, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, pos2, vec2};

const HIGH: f32 = 36.0;

pub fn ui(ui: &mut Ui, cx: &mut Cx, r: Rect) {
    let p = &cx.ed.play;
    // Wer spielt, soll nur das Spiel sehen
    if p.captured || p.length <= 0.0 || r.width() < 320.0 {
        return;
    }
    let size = vec2((r.width() - 32.0).min(980.0), HIGH);
    let at = Rect::from_center_size(pos2(r.center().x, r.bottom() - 14.0 - HIGH / 2.0), size);
    let line = Stroke::new(1.0, theme::LINE);
    ui.painter().rect(at, 8.0, theme::POPUP.gamma_multiply(0.96), line, StrokeKind::Inside);
    // Klicks zwischen die Knöpfe gehören nicht dem Spiel
    ui.interact(at, ui.scope_id().with("timeline"), Sense::click_and_drag());
    let row = UiBuilder::new().max_rect(at.shrink2(vec2(8.0, 4.0))).layout(Layout::left_to_right(Align::Center));
    ui.scope_builder(row, |ui| {
        ui.spacing_mut().item_spacing.x = 1.0;
        let runs = cx.ed.play.mode == Mode::Running;
        button(ui, cx, "play.rewind", icons::REWIND, false);
        button(ui, cx, "play.back", icons::SKIP_BACK, false);
        button(ui, cx, "play.start", if runs { icons::PAUSE } else { icons::PLAY }, false);
        button(ui, cx, "play.step", icons::SKIP_FORWARD, false);
        button(ui, cx, "play.again", icons::REPEAT, cx.ed.play.again);
        ui.add_space(10.0);
        track(ui, cx);
    });
}
fn button(ui: &mut Ui, cx: &mut Cx, id: &str, icon: &str, down: bool) {
    let Some(a) = action::find(id) else { return };
    let tip = match id {
        "play.start" if cx.ed.play.past && !down => {
            "Play on from here. What came after this moment is forgotten".into()
        }
        _ => a.title.to_string(),
    };
    let tip = format!("{tip}  ({})", cx.ed.keys.text(a));
    let on = (a.on)(cx);
    if widgets::tool(ui, on, down, theme::icon(icon), &tip, 28.0).clicked() {
        cx.ed.run(a.id);
    }
}
/// Die Leiste selbst, rechts daneben die Zeiten
fn track(ui: &mut Ui, cx: &mut Cx) {
    let p = &cx.ed.play;
    let all = ui.available_rect_before_wrap();
    let (r, text) = all.split_left_right_at_x(all.right() - 116.0);
    let resp =
        ui.interact(r, ui.scope_id().with("track"), Sense::click_and_drag()).on_hover_cursor(CursorIcon::PointingHand);
    let x = |t: f32| r.left() + r.width() * (t / p.length).clamp(0.0, 1.0);
    let time = |x: f32| ((x - r.left()) / r.width()).clamp(0.0, 1.0) * p.length;
    // Beim Ziehen zeigt der Griff schon auf das Ziel, gerechnet wird erst beim Loslassen
    let held = resp.interact_pointer_pos().filter(|_| resp.dragged() || resp.is_pointer_button_down_on());
    let shown = held.map(|m| time(m.x)).or(p.winding.map(|w| w[1])).unwrap_or(p.at);
    resp.named(egui::Role::Slider, "Recording").holds(&format!("{} / {}", clock(shown), clock(p.length)));
    let g = ui.painter();
    let bar = Rect::from_center_size(r.center(), vec2(r.width(), 6.0));
    g.rect_filled(bar, 3.0, theme::WELL);
    let here = p.winding.map_or(p.at, |w| w[0]);
    g.rect_filled(bar.with_max_x(x(here).max(bar.left() + 1.0)), 3.0, theme::ACCENT_DIM);
    let color = if held.is_some() || p.winding.is_some() { theme::WARN } else { theme::ACCENT };
    g.circle_filled(pos2(x(shown), r.center().y), if resp.hovered() || held.is_some() { 7.0 } else { 5.5 }, color);
    let label = format!("{} / {}", clock(shown), clock(p.length));
    g.text(text.right_center(), Align2::RIGHT_CENTER, label, FontId::monospace(11.5), theme::TEXT);
    // Über der Maus: welcher Augenblick
    if let Some(m) = resp.hover_pos().or(held) {
        let (t, at) = (time(m.x), pos2(m.x.clamp(r.left(), r.right()), r.top() - 12.0));
        let job = g.layout_no_wrap(clock(t), FontId::monospace(11.0), theme::BRIGHT);
        let plate = Rect::from_center_size(at, job.size() + vec2(10.0, 4.0));
        g.rect_filled(plate, 4.0, theme::POPUP);
        g.galley(plate.min + vec2(5.0, 2.0), job, theme::BRIGHT);
    }
    let go = (resp.drag_stopped() || resp.clicked()).then(|| ui.input(|i| i.pointer.latest_pos())).flatten();
    if let Some(m) = go {
        let t = time(m.x);
        cx.ed.ask(Ask::Rewind(t));
    }
    if cx.ed.play.winding.is_some() {
        ui.ctx().request_repaint();
    }
}
/// Minuten, Sekunden und Hundertstel
fn clock(t: f32) -> String {
    let c = (t.max(0.0) * 100.0).round() as u32;
    format!("{}:{:02}.{:02}", c / 6000, c / 100 % 60, c % 100)
}

#[cfg(test)]
mod tests {
    #[test]
    fn times_are_readable() {
        assert_eq!(["0:00.00", "0:59.99", "2:05.50"], [0.0, 59.99, 125.5].map(super::clock));
    }
}
