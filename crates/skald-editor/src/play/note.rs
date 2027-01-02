use super::told::{short, words};
use crate::{
    editor::Cx,
    inspector::objects::title_of,
    theme::{self, widgets},
};
use egui::{Align, Button, Frame, Label, Layout, Margin, Rect, RichText, Stroke, Ui, UiBuilder, vec2};
use skald_edit::PlayChange;

const HIGH: f32 = 42.0;
const FOOT: f32 = 14.0;
const LEAST: f32 = 340.0;

pub fn ui(ui: &mut Ui, cx: &mut Cx, r: Rect) -> Option<Rect> {
    let ticked = cx.ed.ticked().filter(|_| r.width() > LEAST)?;
    let list = cx.ed.play.changes.list(false).to_vec();
    let title = match list.len() {
        1 => "1 change while playing".to_string(),
        n => format!("{n} changes while playing"),
    };
    let about = list.first().map(about).unwrap_or_default();
    let known = ui.make_persistent_id("changes of playing");
    let wide = ui.data(|d| d.get_temp::<f32>(known)).unwrap_or(LEAST);
    let corner = r.center_bottom() - vec2(wide.min(r.width() - 16.0) / 2.0, FOOT + HIGH);
    let at = Rect::from_min_size(corner, vec2(r.right() - corner.x, HIGH));
    let [mut keep, mut discard, mut all] = [false; 3];
    let inner = ui.scope_builder(UiBuilder::new().max_rect(at), |ui| {
        let look = Frame::new().fill(theme::popup()).stroke(Stroke::new(1.0, theme::rim())).corner_radius(11);
        look.inner_margin(Margin { left: 14, right: 6, top: 6, bottom: 6 }).show(ui, |ui| {
            let row = Layout::left_to_right(Align::Center);
            ui.allocate_ui_with_layout(vec2(ui.available_width(), HIGH - 12.0), row, |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.add(Label::new(theme::strong(title)).extend());
                if r.width() > 760.0 {
                    let text = widgets::cut(ui, &about, 13.0, theme::weak(), 260.0);
                    ui.add(Label::new(text).extend());
                }
                let size = vec2(64.0, 28.0);
                let main = RichText::new("Keep").color(theme::on_accent());
                keep = ui.add(Button::new(main).fill(theme::accent()).min_size(size)).clicked();
                discard = ui.add(Button::new("Discard").min_size(size)).clicked();
                all = list.len() > 1 && ui.add(Button::new("Show all").min_size(size)).clicked();
            });
        })
    });
    let shown = inner.inner.response.rect;
    if (shown.width() - wide).abs() > 0.5 {
        ui.data_mut(|d| d.insert_temp(known, shown.width()));
        ui.ctx().request_repaint();
    }
    if keep {
        if !ticked.contains(&true) {
            cx.ed.tick(list.iter().map(|l| l.meanwhile.is_none()).collect());
        }
        cx.ed.keep_changes();
    } else if discard {
        cx.ed.discard_changes();
    } else if all {
        cx.ed.show.push("changes".into());
    }
    Some(shown)
}
fn about(l: &PlayChange) -> String {
    match words(l) {
        (_, Some(says)) => format!("{} {says}", l.name),
        (key, None) => format!("{}, {} {} → {}", l.name, title_of(&key), short(&l.old), short(&l.new)),
    }
}
