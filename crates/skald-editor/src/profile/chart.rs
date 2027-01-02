use super::state::Profile;
use crate::named::Named;
use crate::theme;
use egui::{Align2, Color32, FontId, Rect, Sense, Shape, Stroke, Ui, pos2, vec2};
use skald_profile::{Frame, KEEP, high};

pub const CPU: Color32 = Color32::from_rgb(0x6a, 0x9f, 0xd8);
pub const GPU: Color32 = theme::picture::ACCENT;

pub fn ui(ui: &mut Ui, p: &mut Profile) {
    let r = ui.available_rect_before_wrap().shrink2(vec2(6.0, 2.0));
    let resp = ui.interact(r, ui.scope_id().with("frames"), Sense::click_and_drag());
    resp.named(egui::Role::Canvas, "Time of every frame");
    let g = ui.painter_at(r);
    g.rect_filled(r, 4.0, theme::well());
    let (rec, target) = (p.shown(), p.target_ms());
    let frames = &rec.frames;
    let was: &[f32] = p.was.as_ref().map_or(&[], |w| &w.times);
    let most = frames.iter().map(|f| f.ms.max(f.work()).max(f.card_ms));
    let high = high(most.chain(was.iter().copied()).collect(), target);
    let y = |ms: f32| r.bottom() - (ms / high).min(1.0) * (r.height() - 4.0);
    let w = r.width() / KEEP as f32;
    let first = KEEP.saturating_sub(frames.len());
    let x = |k: usize| r.left() + (first + k) as f32 * w;
    let picked = p.pick;
    for (k, f) in frames.iter().enumerate() {
        let bar = Rect::from_min_max(pos2(x(k), y(f.ms)), pos2(x(k) + w.max(1.0), r.bottom()));
        let ink = if f.ms > target * 1.5 { theme::bad().gamma_multiply(0.45) } else { theme::raised() };
        g.rect_filled(bar, 0.0, if Some(f.nr) == picked { theme::edge() } else { ink });
        if rec.stutters.iter().any(|s| s.frame.nr == f.nr) {
            g.circle_filled(pos2(x(k) + w / 2.0, r.top() + 5.0), 2.5, theme::bad());
        }
    }
    let line = |pts: Vec<_>, ink| {
        g.add(Shape::line(pts, Stroke::new(1.4, ink)));
    };
    let gap = KEEP.saturating_sub(was.len());
    let old = was.iter().take(KEEP).enumerate();
    line(old.map(|(k, ms)| pos2(r.left() + (gap + k) as f32 * w, y(*ms))).collect(), theme::faint());
    let all = |of: fn(&Frame) -> f32| {
        frames.iter().enumerate().map(|(k, f)| pos2(x(k) + w / 2.0, y(of(f)))).collect::<Vec<_>>()
    };
    line(all(Frame::work), CPU);
    line(all(|f| f.card_ms), GPU);
    g.hline(r.x_range(), y(target), Stroke::new(1.0, theme::good().gamma_multiply(0.7)));
    let text = format!("target {:.0} fps, {target:.1} ms", 1000.0 / target);
    let at = pos2(r.left() + 5.0, y(target) - 1.0);
    g.text(at, Align2::LEFT_BOTTOM, text, FontId::proportional(10.0), theme::good());
    if let Some(k) = p.since().and_then(|n| frames.iter().position(|f| f.nr > n)) {
        g.vline(x(k), r.y_range(), Stroke::new(1.0, theme::good()));
    }
    let mut key = vec![("Processor", CPU), ("Graphics card", GPU), ("Whole frame", theme::weak())];
    if !was.is_empty() {
        key.push(("Compared with", theme::faint()));
    }
    let size = vec2(110.0, 6.0 + key.len() as f32 * 14.0);
    g.rect_filled(
        Rect::from_min_size(pos2(r.right() - size.x, r.top()), size),
        4.0,
        theme::well().gamma_multiply(0.85),
    );
    for (i, (t, ink)) in key.into_iter().enumerate() {
        let at = pos2(r.right() - 92.0, r.top() + 10.0 + i as f32 * 14.0);
        g.rect_filled(Rect::from_center_size(at - vec2(8.0, 0.0), vec2(8.0, 3.0)), 1.0, ink);
        g.text(at, Align2::LEFT_CENTER, t, FontId::proportional(10.5), theme::weak());
    }
    let mouse = resp.interact_pointer_pos().or(resp.hover_pos());
    let under = mouse.map(|m| ((m.x - r.left()).max(0.0) / w) as usize).and_then(|k| k.checked_sub(first));
    let Some((k, f)) = under.and_then(|k| Some((k, frames.get(k)?))) else { return };
    g.vline(x(k) + w / 2.0, r.y_range(), Stroke::new(1.0, theme::weak()));
    let nr = f.nr;
    let t = format!("Frame {nr}: {:.1} ms\nprocessor {:.1}, card {:.1}", f.ms, f.work(), f.card_ms);
    if resp.clicked() || resp.dragged() {
        p.pick = Some(nr);
    }
    resp.on_hover_text_at_pointer(t);
}
