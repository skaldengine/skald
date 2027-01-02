use super::{state::Profile, tint};
use crate::named::Named;
use crate::theme::{self, widgets};
use egui::{Align2, FontId, Rect, ScrollArea, Sense, Stroke, Ui, pos2, vec2};
use skald_profile::{Bar, Lane, bars};

const ROW: f32 = 19.0;
const GAP: f32 = 8.0;
const LANES: [(Lane, &str); 3] = [(Lane::Main, "Processor"), (Lane::Beside, "Beside it"), (Lane::Card, "Card")];

fn high(all: &[Bar], lane: Lane) -> f32 {
    let deepest = all.iter().filter(|b| b.lane == lane).map(|b| b.row + 1).max();
    deepest.map_or(0.0, |n| n as f32 * ROW + GAP)
}
pub fn ui(ui: &mut Ui, p: &mut Profile) {
    let r = ui.available_rect_before_wrap().shrink2(vec2(6.0, 3.0));
    ui.painter_at(r).rect_filled(r, 4.0, theme::well());
    let Some(f) = p.frame() else { return };
    let all = bars(f);
    let end = all.iter().map(|b| b.from + b.ms).fold(f.ms.max(1.0), f32::max);
    let tall = 15.0 + LANES.iter().map(|l| high(&all, l.0)).sum::<f32>();
    ui.scope_builder(egui::UiBuilder::new().max_rect(r), |ui| {
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let size = vec2(ui.available_width(), tall.max(r.height()));
            let (r, _) = ui.allocate_exact_size(size, Sense::hover());
            lanes(ui, r, &all, end);
        });
    });
}
fn lanes(ui: &mut Ui, r: Rect, all: &[Bar], end: f32) {
    let g = ui.painter_at(r);
    let left = r.left() + 74.0;
    let x = |ms: f32| left + ms / end * (r.right() - 6.0 - left);
    let step = [0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0].into_iter().find(|s| end / s <= 12.0).unwrap_or(100.0);
    for k in 0..=((end / step) as usize).min(100) {
        let ms = k as f32 * step;
        g.vline(x(ms), r.y_range(), Stroke::new(1.0, theme::line()));
        g.text(pos2(x(ms) + 3.0, r.top()), Align2::LEFT_TOP, ms, FontId::proportional(10.0), theme::faint());
    }
    let mut top = r.top() + 15.0;
    for (lane, name) in LANES {
        let deep = high(all, lane);
        if deep == 0.0 {
            continue;
        }
        let at = pos2(r.left() + 7.0, top + ROW / 2.0);
        g.text(at, Align2::LEFT_CENTER, name, FontId::proportional(11.5), theme::weak());
        for (i, b) in all.iter().enumerate().filter(|(_, b)| b.lane == lane) {
            let y = top + b.row as f32 * ROW;
            let to = (x(b.from + b.ms) - 1.0).max(x(b.from) + 1.0);
            let bar = Rect::from_min_max(pos2(x(b.from), y), pos2(to, y + ROW - 2.0));
            let resp = ui.interact(bar, ui.scope_id().with(("bar", i)), Sense::hover());
            resp.says(b.name);
            let c = tint(lane, b.group, b.name);
            g.rect_filled(bar, 2.0, if resp.hovered() { c } else { c.gamma_multiply(0.72) });
            if bar.width() > 26.0 {
                let t = widgets::cut(ui, b.name, 10.5, theme::gap(), bar.width() - 8.0);
                g.galley(bar.left_center() + vec2(4.0, -t.size().y / 2.0), t, theme::gap());
            }
            let whose = if lane == Lane::Card { "Graphics card" } else { b.group.title() };
            resp.on_hover_text(format!("{}: {:.2} ms\n{whose}, {} times", b.name, b.ms, b.calls));
        }
        top += deep;
    }
}
