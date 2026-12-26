use super::{buttons, news::title};
use crate::{
    editor::Cx,
    named::Named,
    theme::{self, icons},
};
use egui::{Align2, FontId, Role, Sense, Stroke, StrokeKind, Ui, vec2};
use std::collections::BTreeSet;

const WIDE: f32 = 150.0;
const SMALL: f32 = 48.0;

pub fn wide(cx: &Cx, wide: bool) -> f32 {
    let r = &cx.ed.review;
    let is_there = r.news.paused || r.news.awake().next().is_some() || !r.names().is_empty();
    match (is_there, wide) {
        (false, _) => 0.0,
        (_, true) => WIDE,
        (_, false) => SMALL,
    }
}
pub fn button(ui: &mut Ui, cx: &mut Cx, width: f32) {
    if width == 0.0 {
        return;
    }
    let r = &cx.ed.review;
    if let Some(soon) = r.news.awake().map(|a| a.1).min() {
        ui.ctx().request_repaint_after(soon);
    }
    let names: BTreeSet<&str> = r.names().into_iter().chain(r.news.awake().map(|a| a.0)).collect();
    let who = match (names.first(), names.len()) {
        (Some(one), 1) => one.to_string(),
        (Some(_), n) => format!("{n} agents"),
        _ => "Agents".into(),
    };
    let (waits, paused) = (r.waits(), r.news.paused);
    let count = if waits > 0 { waits.to_string() } else { String::new() };
    let (area, resp) = ui.allocate_exact_size(vec2(width - 6.0, 26.0), Sense::click());
    resp.named(Role::Button, &who).holds(if paused { "paused" } else { &count });
    let ink = if paused { theme::WEAK } else { theme::AGENT };
    let fill = ink.gamma_multiply(if resp.hovered() { 0.28 } else { 0.16 });
    let p = ui.painter().with_clip_rect(area);
    p.rect(area, 5.0, fill, Stroke::new(1.0, ink.gamma_multiply(0.6)), StrokeKind::Inside);
    let icon = if paused { icons::PAUSE } else { icons::ROBOT };
    let font = FontId::proportional(12.0);
    let text = if width < WIDE { icon.to_string() } else { format!("{icon}  {who}") };
    let end = p.text(area.right_center() - vec2(8.0, 0.0), Align2::RIGHT_CENTER, &count, font.clone(), theme::BRIGHT);
    let room = p.with_clip_rect(area.with_max_x(end.left() - 4.0));
    room.text(area.left_center() + vec2(8.0, 0.0), Align2::LEFT_CENTER, text, font, ink);
    resp.context_menu(|ui| menu(ui, cx));
    let says = match (paused, waits) {
        (true, _) => format!("{who}: paused, nothing changes"),
        (_, 0) => who,
        (_, n) => format!("{who}: {n} to look at"),
    };
    if resp.on_hover_text(format!("{says}\nA right click pauses agents")).clicked() {
        cx.ed.show.push("review".into());
    }
}
fn menu(ui: &mut Ui, cx: &mut Cx) {
    ui.set_min_width(260.0);
    let paused = cx.ed.review.news.paused;
    if ui.button(if paused { "Let agents go on" } else { "Pause agents" }).clicked() {
        cx.ed.run("review.pause");
        ui.close();
    }
    ui.separator();
    buttons(ui, cx);
    ui.separator();
    for (name, out) in cx.ed.review.news.agents() {
        let who = title(&name);
        let text = if out { format!("Let {who} in again") } else { format!("End the connection of {who}") };
        if ui.button(text).clicked() {
            cx.ed.review.news.let_in(&name, out);
            ui.close();
        }
    }
}
