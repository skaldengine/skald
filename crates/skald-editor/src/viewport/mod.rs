mod aim;
pub(crate) mod align;
mod bar;
pub mod cam;
mod commands;
mod compass;
pub mod craft;
mod dots;
mod drop;
pub mod flat;
pub use drop::{ahead, floor, label, place, put_on};
pub(crate) mod fit;
mod fly;
mod gizmo;
pub(crate) mod loading;
mod look;
mod marks;
pub mod proj;
mod shapes;
mod signs;
pub mod stick;
mod surface;
pub(crate) mod timeline;
pub mod tools;
mod ways;

pub use aim::aim;
pub use cam::{Cam, Side};
pub use commands::LIGHT;
pub use dots::turned;
pub use gizmo::world as place_of;
pub use look::{Look, Pivot, Shade, Space, Tool};
pub use proj::Proj;
pub use ways::{short, street};

use crate::named::Named;
use crate::{
    editor::Cx,
    packages::repair,
    paint::PICTURE,
    panel::{Home, Panel, PanelInfo},
    theme::{self, icons},
};
use egui::{Color32, Rect, Sense, Ui, pos2};

pub const PANEL: PanelInfo = PanelInfo {
    id: "viewport",
    title: "Scene",
    icon: icons::PERSPECTIVE,
    help: "The scene in full graphics: fly around, select, move, also while the game runs",
    home: Home::Centre,
    actions: commands::ACTIONS,
    make: || Box::new(Viewport::default()),
};

#[derive(Default)]
struct Viewport {
    fit: fit::Fit,
    tools: tools::Tools,
}
impl Panel for Viewport {
    fn margin(&self) -> i8 {
        0
    }
    fn bar(&self, ui: &mut Ui, cx: &mut Cx) {
        crate::tabs::bar(ui, cx);
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let rect = ui.available_rect_before_wrap();
        cx.ed.look.at = Some(cx.ed.look.window);
        self.fit.step(ui, fit::pixels(ui, rect), &mut cx.ed.look.size);
        let r = ui.interact(rect, ui.scope_id().with("picture"), Sense::click_and_drag());
        r.named(egui::Role::Canvas, "Scene");
        if loading::ui(ui, cx, rect) {
            return;
        }
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        ui.painter().image(PICTURE, rect, uv, Color32::WHITE);
        cx.ed.look.rect = rect;
        crate::sequence::look_through(ui, cx);
        if r.is_pointer_button_down_on() {
            cx.ed.play.screen.front = false;
        }
        let alone = cx.ed.play.on() && cx.ed.play.screen.at.is_none();
        if alone && cx.ed.play.error.is_some() {
            return crate::play::screen::stopped(ui, cx, &r);
        }
        fly::ui(ui, cx, &r);
        align::go_along(cx);
        self.tools.ui(ui, cx, &r);
        bar::ui(ui, cx, rect);
        compass::ui(ui, cx, rect);
        craft::options(ui, cx, rect);
        crate::inside::banner(ui, cx, rect);
        problem(ui, cx, rect);
        gizmo::names(ui, cx);
        self.tools.names(ui, cx);
        if alone {
            timeline::ui(ui, cx, rect);
            let fault = crate::play::fault::ui(ui, cx, rect);
            cx.ed.look.over.extend(fault);
            crate::together::seats(ui, cx, rect);
        }
        if !cx.ed.play.on() {
            let note = crate::play::note::ui(ui, cx, rect);
            cx.ed.look.over.extend(note);
        }
        crate::play::screen::edge(ui, cx, rect);
    }
}
fn problem(ui: &mut Ui, cx: &mut Cx, r: Rect) {
    let packages = &cx.ed.projects.packages;
    let Some(t) = cx.ed.problem.clone().or(packages.hint().cloned()) else { return };
    let (repair, is_hint) = (packages.repair(&t), cx.ed.problem.is_none());
    let place = crate::console::place(&t);
    let text = format!("{}  {t}", icons::WARNING);
    let job =
        ui.painter().layout(text, egui::FontId::proportional(12.5), theme::bright(), (r.width() - 120.0).max(80.0));
    let more = if repair.is_some() { repair::HIGH + 8.0 } else { 0.0 };
    let size = egui::vec2(job.size().x.max(more * 10.0), job.size().y + more) + egui::vec2(24.0, 14.0);
    let at = Rect::from_min_size(pos2(r.center().x - size.x / 2.0, r.bottom() - size.y - 14.0), size);
    let line = egui::Stroke::new(1.0, theme::bad());
    ui.painter().rect(at, 6.0, theme::popup().gamma_multiply(0.96), line, egui::StrokeKind::Inside);
    ui.painter().galley(at.min + egui::vec2(12.0, 7.0), job, theme::bright());
    if place.is_some() || repair.is_some() {
        cx.ed.look.over.push(at);
    }
    if let Some(p) = place {
        let hit = ui.interact(at, ui.scope_id().with("problem"), egui::Sense::click());
        hit.named(egui::Role::Alert, &t);
        if hit.on_hover_text("Show this place").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            crate::code::go(cx, &p);
        }
    }
    if let Some(repair) = repair {
        let foot = at.shrink2(egui::vec2(12.0, 7.0));
        repair::banner(ui, cx, &repair, foot.with_min_y(foot.bottom() - repair::HIGH), is_hint);
    }
}
pub fn below(cx: &Cx, p: glam::Vec3, own: &std::collections::HashSet<u32>) -> Option<glam::Vec3> {
    surface::ray(cx, p, glam::Vec3::NEG_Y, own).map(|h| h.pos)
}
