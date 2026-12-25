//! Die letzten Bilder nebeneinander: ganze Zeit als Balken, Prozessor und Grafikkarte als Linien.
use super::{Frame, KEEP, Profile};
use crate::named::Named;
use crate::theme;
use egui::{Align2, Color32, FontId, Rect, Sense, Shape, Stroke, Ui, pos2, vec2};

pub const CPU: Color32 = Color32::from_rgb(0x6a, 0x9f, 0xd8);
pub const GPU: Color32 = theme::ACCENT;

pub fn ui(ui: &mut Ui, p: &mut Profile) {
    let r = ui.available_rect_before_wrap().shrink2(vec2(6.0, 2.0));
    let resp = ui.interact(r, ui.scope_id().with("frames"), Sense::click_and_drag());
    resp.named(egui::Role::Canvas, "Time of every frame");
    let g = ui.painter_at(r);
    g.rect_filled(r, 4.0, theme::WELL);
    // Einzelne Ausreißer sollen die Kurve nicht platt drücken
    let mut all: Vec<f32> = p.frames.iter().map(|f| f.ms.max(f.cpu_ms()).max(f.gpu_ms)).collect();
    all.sort_by(f32::total_cmp);
    let high = (all[all.len() * 98 / 100] * 1.25).clamp(20.0, 250.0);
    let y = |ms: f32| r.bottom() - (ms / high).min(1.0) * (r.height() - 4.0);
    let w = r.width() / KEEP as f32;
    let first = KEEP - p.frames.len();
    let x = |k: usize| r.left() + (first + k) as f32 * w;
    for (ms, t) in [(16.7, "60 fps"), (33.3, "30 fps"), (8.3, "120 fps")] {
        if ms < high {
            g.hline(r.x_range(), y(ms), Stroke::new(1.0, theme::LINE));
            let at = pos2(r.left() + 5.0, y(ms) - 1.0);
            g.text(at, Align2::LEFT_BOTTOM, t, FontId::proportional(10.0), theme::FAINT);
        }
    }
    let picked = p.shown().map(|f| f.nr);
    for (k, f) in p.frames.iter().enumerate() {
        let bar = Rect::from_min_max(pos2(x(k), y(f.ms)), pos2(x(k) + w.max(1.0), r.bottom()));
        let ink = if Some(f.nr) == picked && p.pick.is_some() { theme::EDGE } else { theme::RAISED };
        g.rect_filled(bar, 0.0, if f.ms > 33.4 { theme::BAD.gamma_multiply(0.45) } else { ink });
    }
    let line = |of: fn(&Frame) -> f32, ink| {
        let pts: Vec<_> = p.frames.iter().enumerate().map(|(k, f)| pos2(x(k) + w / 2.0, y(of(f)))).collect();
        g.add(Shape::line(pts, Stroke::new(1.4, ink)));
    };
    line(Frame::cpu_ms, CPU);
    line(|f| f.gpu_ms, GPU);
    if p.base.is_some()
        && let Some(k) = p.frames.iter().position(|f| f.nr > p.since)
    {
        g.vline(x(k), r.y_range(), Stroke::new(1.0, theme::GOOD));
    }
    let key = Rect::from_min_size(pos2(r.right() - 106.0, r.top()), vec2(106.0, 48.0));
    g.rect_filled(key, 4.0, theme::WELL.gamma_multiply(0.85));
    for (i, (t, ink)) in [("Processor", CPU), ("Graphics card", GPU), ("Whole frame", theme::WEAK)].iter().enumerate() {
        let at = pos2(r.right() - 88.0, r.top() + 10.0 + i as f32 * 14.0);
        g.rect_filled(Rect::from_center_size(at - vec2(8.0, 0.0), vec2(8.0, 3.0)), 1.0, *ink);
        g.text(at, Align2::LEFT_CENTER, *t, FontId::proportional(10.5), theme::WEAK);
    }
    let under = resp.hover_pos().map(|m| ((m.x - r.left()) / w) as usize).and_then(|k| k.checked_sub(first));
    let Some((k, f)) = under.and_then(|k| Some((k, p.frames.get(k)?))) else { return };
    g.vline(x(k) + w / 2.0, r.y_range(), Stroke::new(1.0, theme::WEAK));
    let nr = f.nr;
    let t = format!("{:.1} ms\nprocessor {:.1}, card {:.1}", f.ms, f.cpu_ms(), f.gpu_ms);
    if resp.clicked() || resp.dragged() {
        p.pick = Some(nr);
    }
    resp.on_hover_text_at_pointer(t);
}
