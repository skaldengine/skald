use super::{
    bar::{self, Bar, HIGH},
    layout, menu,
};
use crate::named::Named;
use crate::{
    action,
    editor::Cx,
    play::Mode,
    review,
    theme::{self, icons, widgets},
    together,
};
use egui::{
    Align, Align2, Color32, CornerRadius, Frame, Layout, Margin, Panel, Rangef, Rect, Sense, Stroke, Ui, UiBuilder,
    pos2, vec2,
};

const NARROW: f32 = 760.0;

pub fn ui(ui: &mut Ui, cx: &mut Cx, bar: &mut Bar) {
    let f = Frame::new().fill(theme::GAP).inner_margin(Margin { left: 10, right: 8, top: 4, bottom: 4 });
    Panel::top("top").exact_size(HIGH).show_separator_line(false).frame(f).show(ui, |ui| {
        let all = ui.max_rect().with_max_x(ui.max_rect().right() - bar.room());
        let known = ui.scope_id().with("play");
        let wide: f32 = ui.data(|d| d.get_temp(known)).unwrap_or(148.0 + together::WIDTH);
        let middle = pos2(ui.ctx().content_rect().center().x, all.center().y);
        let mut mid = Rect::from_center_size(middle, vec2(wide, 28.0));
        let (mut menus, mut others) = (all.left(), all.right());
        let row = UiBuilder::new().max_rect(all).layout(Layout::left_to_right(Align::Center));
        ui.scope_builder(row, |ui| {
            if theme::logo::show(ui, 24.0).on_hover_text("Start page").clicked() {
                cx.ed.show.push("start".into());
            }
            ui.add_space(4.0);
            let shown = ui.scope(|ui| {
                let w = &mut ui.visuals_mut().widgets;
                w.inactive.weak_bg_fill = Color32::TRANSPARENT;
                w.inactive.bg_stroke = Stroke::NONE;
                w.hovered.bg_stroke = Stroke::NONE;
                w.open.bg_stroke = Stroke::NONE;
                ui.spacing_mut().item_spacing.x = 1.0;
                if all.width() < NARROW { menu::one(ui, cx) } else { menu::bar(ui, cx) }
            });
            menus = shown.response.rect.right();
            mid = mid.translate(vec2((menus + 8.0 - mid.left()).max(0.0), 0.0));
            let wide = all.right() - mid.right() > 390.0;
            let agents = review::wide(cx, wide);
            let room = (all.right() - mid.right() - agents - if wide { 170.0 } else { 50.0 }).clamp(30.0, 220.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                layout::menu::button(ui, cx, wide);
                review::button(ui, cx, agents);
                others = search(ui, cx, room).left();
            });
        });
        let play = ui.place(mid, |ui: &mut Ui| play(ui, cx)).rect;
        if (play.width() - wide).abs() > 0.5 {
            ui.data_mut(|d| d.insert_temp(known, play.width()));
            ui.ctx().request_repaint();
        }
        let free = [Rangef::new(menus + 2.0, play.left() - 2.0), Rangef::new(play.right() + 2.0, others - 2.0)];
        if bar.own {
            let text = format!("{}  –  {}", cx.ed.docs.scene, cx.ed.game);
            bar::title(ui, &text, Rangef::new(menus + 14.0, play.left() - 14.0), middle.y);
        }
        bar.over(ui.ctx(), HIGH, if cx.ed.palette.is_some() { &[] } else { &free });
    });
}
fn search(ui: &mut Ui, cx: &mut Cx, wide: f32) -> Rect {
    let (r, resp) = ui.allocate_exact_size(vec2(wide, 26.0), Sense::click());
    resp.named(egui::Role::Button, "Search everything");
    let line = if resp.hovered() { theme::EDGE } else { theme::LINE };
    let p = ui.painter();
    p.rect(r, 5.0, theme::WELL, Stroke::new(1.0, line), egui::StrokeKind::Inside);
    let font = egui::FontId::proportional(12.0);
    let text = format!("{}{}", icons::MAGNIFYING_GLASS, if wide > 150.0 { "  Search everything" } else { "" });
    p.text(r.left_center() + vec2(9.0, 0.0), Align2::LEFT_CENTER, text, font.clone(), theme::WEAK);
    let keys = action::find("palette").map(|a| cx.ed.keys.text(a)).unwrap_or_default();
    if wide > 200.0 {
        p.text(r.right_center() - vec2(9.0, 0.0), Align2::RIGHT_CENTER, &keys, font, theme::FAINT);
    }
    if resp.on_hover_text(format!("Search everything  ({keys})")).clicked() {
        cx.ed.palette = Some(Default::default());
    }
    r
}
fn play(ui: &mut Ui, cx: &mut Cx) -> egui::Response {
    let m = cx.ed.play.mode;
    let edge = if m == Mode::Edit { theme::LINE } else { theme::ACCENT_DIM };
    let f = Frame::new().fill(theme::PANEL).stroke(Stroke::new(1.0, edge)).corner_radius(CornerRadius::same(6));
    f.show(ui, |ui| {
        ui.set_height(26.0);
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let start = if m == Mode::Edit { (icons::PLAY, theme::GOOD) } else { (icons::STOP, theme::BAD) };
            for (id, icon, color) in [
                ("play.start", start.0, start.1),
                ("play.pause", icons::PAUSE, if m == Mode::Paused { theme::WARN } else { theme::TEXT }),
                ("play.step", icons::SKIP_FORWARD, theme::TEXT),
                ("play.camera", icons::VIDEO_CAMERA, theme::TEXT),
            ] {
                let Some(a) = action::find(id) else { continue };
                let on = (a.on)(cx) && cx.live.is_some();
                let tip = format!("{}  ({})", a.title, cx.ed.keys.text(a));
                if widgets::tool(ui, on, a.checked.is_some_and(|f| f(cx)), theme::solid(icon).color(color), &tip, 36.0)
                    .clicked()
                {
                    cx.ed.run(a.id);
                }
            }
            together::rule(ui);
            let w = &mut ui.visuals_mut().widgets;
            for s in [&mut w.inactive, &mut w.hovered, &mut w.open] {
                (s.weak_bg_fill, s.bg_stroke) = (Color32::TRANSPARENT, Stroke::NONE);
            }
            together::button(ui, cx);
        });
    })
    .response
}
