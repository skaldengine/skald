use crate::{
    editor::Cx,
    packages::repair,
    theme::{self, icons, widgets},
};
use egui::{FontId, Rect, Ui, pos2};
use std::time::Duration;

const AGAIN: Duration = Duration::from_millis(400);

pub fn ui(ui: &mut Ui, cx: &mut Cx, rect: Rect) -> bool {
    if cx.live.is_some() {
        return false;
    }
    ui.painter().rect_filled(rect, 0.0, theme::well());
    if let Some(mut e) = cx.ed.play.error.clone() {
        let packages = &cx.ed.projects.packages;
        if let Some(hint) = packages.hint().filter(|_| packages.repair(&e).is_none()) {
            e = format!("{e}\n\n{hint}");
        }
        let end = failed(ui, rect, &e);
        repair::below(ui, cx, &e, rect, end);
        ui.ctx().request_repaint_after(AGAIN);
    } else {
        widgets::empty(ui, icons::HOURGLASS_MEDIUM, "Loading the game", &progress());
        ui.ctx().request_repaint();
    }
    true
}
fn failed(ui: &Ui, r: Rect, e: &str) -> f32 {
    let (p, wide) = (ui.painter().with_clip_rect(r), (r.width() - 60.0).clamp(80.0, 720.0));
    let text = |t: &str, size: f32, ink| p.layout(t.into(), FontId::proportional(size), ink, wide);
    let all = [
        text(icons::WARNING, 30.0, theme::bad()),
        text("The game could not be loaded", 15.0, theme::bright()),
        text(e, 12.5, theme::text()),
        text(
            "As soon as a file of the game changes, it is tried again. The console has every message.",
            11.5,
            theme::weak(),
        ),
    ];
    let high: f32 = all.iter().map(|g| g.size().y + 10.0).sum();
    let mut y = (r.center().y - high / 2.0).max(r.top() + 10.0);
    for g in all {
        let (at, down) = (pos2(r.center().x - g.size().x / 2.0, y), g.size().y + 10.0);
        p.galley(at, g, theme::text());
        y += down;
    }
    y
}
fn progress() -> String {
    const STAGES: [&str; 5] =
        ["Graphics card", "Preparing shaders", "Loading models", "Loading textures", "Building the world"];
    let (s, share) = skald_render::LOAD.get();
    format!("{}  {:.0} %", STAGES[(s as usize).min(4)], share * 100.0)
}
