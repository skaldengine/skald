use super::{
    bar::{Bar, HIGH},
    layout, menu,
};
use crate::named::Named;
use crate::{
    action,
    editor::Cx,
    play::Mode,
    projects, review,
    theme::{self, icons, widgets},
    together,
};
use egui::{
    Align, Align2, Color32, CornerRadius, Frame, Layout, Margin, Panel, Rangef, Rect, Sense, Stroke, Ui, UiBuilder,
    pos2, vec2,
};

const NARROW: f32 = 820.0;
const SEARCH: f32 = 190.0;

pub fn ui(ui: &mut Ui, cx: &mut Cx, bar: &mut Bar) {
    let f = Frame::new().fill(theme::gap()).inner_margin(Margin { left: 12, right: 8, top: 6, bottom: 6 });
    Panel::top("top").exact_size(HIGH).show_separator_line(false).frame(f).show(ui, |ui| {
        let all = ui.max_rect().with_max_x(ui.max_rect().right() - bar.room());
        let known = ui.scope_id().with("play");
        let wide: f32 = ui.data(|d| d.get_temp(known)).unwrap_or(160.0 + together::WIDTH);
        let middle = pos2(ui.ctx().content_rect().center().x, all.center().y);
        let mut mid = Rect::from_center_size(middle, vec2(wide, 32.0));
        let (mut menus, mut others) = (all.left(), all.right());
        let row = UiBuilder::new().max_rect(all).layout(Layout::left_to_right(Align::Center));
        ui.scope_builder(row, |ui| {
            if theme::logo::show(ui, 22.0).on_hover_text("Start page").clicked() {
                cx.ed.show.push("start".into());
            }
            let shown = ui.scope(|ui| {
                let w = &mut ui.visuals_mut().widgets;
                w.inactive.weak_bg_fill = Color32::TRANSPARENT;
                w.inactive.fg_stroke.color = theme::weak();
                ui.spacing_mut().item_spacing.x = 1.0;
                projects::menu::button(ui, cx);
                ui.add_space(4.0);
                if all.width() < NARROW { menu::one(ui, cx) } else { menu::bar(ui, cx) }
            });
            menus = shown.response.rect.right();
            mid = mid.translate(vec2((menus + 8.0 - mid.left()).max(0.0), 0.0));
            let free = all.right() - mid.right();
            let agents = review::wide(cx, free > 330.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                layout::menu::button(ui, cx);
                review::button(ui, cx, agents);
                others = search(ui, cx, (free - agents - 50.0).clamp(30.0, SEARCH)).left();
            });
        });
        let play = ui.place(mid, |ui: &mut Ui| play(ui, cx)).rect;
        if (play.width() - wide).abs() > 0.5 {
            ui.data_mut(|d| d.insert_temp(known, play.width()));
            ui.ctx().request_repaint();
        }
        let free = [Rangef::new(menus + 2.0, play.left() - 2.0), Rangef::new(play.right() + 2.0, others - 2.0)];
        bar.over(ui.ctx(), HIGH, if cx.ed.palette.is_some() { &[] } else { &free });
    });
}
fn search(ui: &mut Ui, cx: &mut Cx, wide: f32) -> Rect {
    let (r, resp) = ui.allocate_exact_size(vec2(wide, 30.0), Sense::click());
    resp.named(egui::Role::Button, "Search everything");
    let p = ui.painter();
    p.rect_filled(r, 8.0, if resp.hovered() { theme::hover() } else { theme::field() });
    let (font, left) = (egui::FontId::proportional(13.0), Align2::LEFT_CENTER);
    let icon = egui::FontId::proportional(14.0);
    if wide < 120.0 {
        p.text(r.center(), Align2::CENTER_CENTER, icons::MAGNIFYING_GLASS, icon, theme::weak());
    } else {
        p.text(r.left_center() + vec2(9.0, 0.0), left, icons::MAGNIFYING_GLASS, icon, theme::weak());
        p.text(r.left_center() + vec2(29.0, 0.0), left, "Search", font, theme::weak());
    }
    let keys = action::find("palette").map(|a| cx.ed.keys.text(a)).unwrap_or_default();
    if wide > 160.0 {
        let font = egui::FontId::proportional(11.5);
        p.text(r.right_center() - vec2(9.0, 0.0), Align2::RIGHT_CENTER, &keys, font, theme::faint());
    }
    if resp.on_hover_text(format!("Search everything  ({keys})")).clicked() {
        cx.ed.palette = Some(Default::default());
    }
    r
}
fn play(ui: &mut Ui, cx: &mut Cx) -> egui::Response {
    let m = cx.ed.play.mode;
    let edge = if m == Mode::Edit { theme::line() } else { theme::accent() };
    let f = Frame::new()
        .fill(theme::panel())
        .stroke(Stroke::new(1.0, edge))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(2, 0));
    f.show(ui, |ui| {
        ui.set_height(30.0);
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let start = if m == Mode::Edit { (icons::PLAY, theme::good()) } else { (icons::STOP, theme::bad()) };
            for (id, icon, color) in [
                ("play.start", start.0, start.1),
                ("play.pause", icons::PAUSE, if m == Mode::Paused { theme::warn() } else { theme::text() }),
                ("play.step", icons::SKIP_FORWARD, theme::text()),
                ("play.camera", icons::VIDEO_CAMERA, theme::text()),
            ] {
                let Some(a) = action::find(id) else { continue };
                let on = (a.on)(cx) && cx.live.is_some();
                let tip = format!("{}  ({})", a.title, cx.ed.keys.text(a));
                if widgets::tool(ui, on, a.checked.is_some_and(|f| f(cx)), theme::solid(icon).color(color), &tip, 38.0)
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
