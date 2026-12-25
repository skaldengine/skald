//! Ein Bild als Zeitachse: oben der Prozessor mit dem, was ineinander steckt, unten die Durchgänge der Grafikkarte.
use super::{Part, Profile, ink};
use crate::named::Named;
use crate::theme::{self, widgets};
use egui::{Align2, FontId, Rect, Sense, Stroke, Ui, pos2, vec2};

const ROW: f32 = 19.0;

/// Beginn und Dauer jedes Teils. Teile stehen hintereinander, ihre eigenen Teile beginnen mit ihnen
pub fn spans(parts: &[Part]) -> Vec<(f32, f32)> {
    let mut at = vec![0.0f32];
    parts
        .iter()
        .map(|p| {
            let d = p.depth as usize;
            at.truncate(d + 1);
            while at.len() <= d {
                at.push(*at.last().unwrap());
            }
            let from = at[d];
            at[d] = from + p.ms;
            at.push(from);
            (from, p.ms)
        })
        .collect()
}
pub fn ui(ui: &mut Ui, p: &mut Profile) {
    let r = ui.available_rect_before_wrap().shrink2(vec2(6.0, 3.0));
    let g = ui.painter_at(r);
    g.rect_filled(r, 4.0, theme::WELL);
    let Some(f) = p.shown() else { return };
    let end = f.ms.max(f.cpu_ms()).max(f.gpu.iter().filter(|p| p.depth == 0).map(|p| p.ms).sum()).max(1.0);
    let left = r.left() + 74.0;
    let x = |ms: f32| left + ms / end * (r.right() - 6.0 - left);
    let step = [0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0].into_iter().find(|s| end / s <= 12.0).unwrap_or(100.0);
    for k in 0..=(end / step) as usize {
        let ms = k as f32 * step;
        g.vline(x(ms), r.y_range(), Stroke::new(1.0, theme::LINE));
        g.text(pos2(x(ms) + 3.0, r.top()), Align2::LEFT_TOP, ms, FontId::proportional(10.0), theme::FAINT);
    }
    let mut top = r.top() + 15.0;
    for (name, parts) in [("Processor", &f.cpu), ("Card", &f.gpu)] {
        g.text(
            pos2(r.left() + 7.0, top + ROW / 2.0),
            Align2::LEFT_CENTER,
            name,
            FontId::proportional(11.5),
            theme::WEAK,
        );
        for (i, (q, (from, ms))) in parts.iter().zip(spans(parts)).enumerate() {
            let y = top + q.depth as f32 * ROW;
            let bar =
                Rect::from_min_max(pos2(x(from), y), pos2((x(from + ms) - 1.0).max(x(from) + 1.0), y + ROW - 2.0));
            let resp = ui.interact(bar, ui.scope_id().with((name, i)), Sense::hover());
            resp.says(&q.name);
            let c = ink(&q.name);
            g.rect_filled(bar, 2.0, if resp.hovered() { c } else { c.gamma_multiply(0.72) });
            if bar.width() > 26.0 {
                let t = widgets::cut(ui, &q.name, 10.5, theme::GAP, bar.width() - 8.0);
                g.galley(bar.left_center() + vec2(4.0, -t.size().y / 2.0), t, theme::GAP);
            }
            resp.on_hover_text(format!("{}: {ms:.2} ms", q.name));
        }
        let deep = parts.iter().map(|p| p.depth).max().unwrap_or(0) as f32 + 1.0;
        top += deep * ROW + 8.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parts_stand_inside_their_parent() {
        let p = |name: &str, depth, ms| Part { name: name.into(), depth, ms };
        let v = [p("step", 0, 5.0), p("a", 1, 2.0), p("aa", 2, 1.0), p("b", 1, 1.0), p("draw", 0, 3.0), p("c", 1, 1.0)];
        let at: Vec<f32> = spans(&v).iter().map(|s| s.0).collect();
        assert_eq!(at, [0.0, 0.0, 0.0, 2.0, 5.0, 5.0]);
    }
}
