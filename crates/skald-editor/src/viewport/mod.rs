//! Der Bildbereich: das Spiel in voller Grafik, darüber Werkzeuge, Griffe und Symbole.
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
pub use drop::{ahead, label, place, put_on};
mod fly;
mod gizmo;
mod look;
pub mod proj;
mod shapes;
mod signs;
pub mod stick;
mod surface;
mod timeline;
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
    paint::PICTURE,
    panel::{Home, Panel, PanelInfo},
    theme::{self, icons},
};
use egui::{Color32, Rect, Sense, Ui, pos2};
use std::time::Instant;

pub const PANEL: PanelInfo = PanelInfo {
    id: "viewport",
    title: "Viewport",
    icon: icons::PERSPECTIVE,
    help: "The game in full graphics: fly around, select, move, play",
    home: Home::Centre,
    actions: commands::ACTIONS,
    make: || Box::new(Viewport::default()),
};

#[derive(Default)]
struct Viewport {
    /// Neue Größe, die noch zur Ruhe kommt
    wish: Option<([u32; 2], Instant)>,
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
        self.fit(ui, cx, rect);
        let r = ui.interact(rect, ui.scope_id().with("picture"), Sense::click_and_drag());
        r.named(egui::Role::Canvas, "Scene");
        if cx.live.is_none() {
            ui.painter().rect_filled(rect, 0.0, theme::WELL);
            if let Some(e) = &cx.ed.play.error {
                failed(ui, rect, e);
                // Ändert sich eine Datei, beginnt das Laden von vorn
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(400));
                return;
            }
            theme::widgets::empty(ui, icons::HOURGLASS_MEDIUM, "Loading the game", &progress());
            ui.ctx().request_repaint();
            return;
        }
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        ui.painter().image(PICTURE, rect, uv, Color32::WHITE);
        cx.ed.look.rect = rect;
        crate::sequence::look_through(ui, cx);
        if cx.ed.play.on() {
            self.playing(ui, cx, &r);
            timeline::ui(ui, cx, rect);
            crate::together::seats(ui, cx, rect);
        } else {
            fly::ui(ui, cx, &r);
            align::go_along(cx);
            self.tools.ui(ui, cx, &r);
            bar::ui(ui, cx, rect);
            compass::ui(ui, cx, rect);
            craft::options(ui, cx, rect);
            crate::inside::banner(ui, cx, rect);
            problem(ui, cx, rect);
            played(ui, cx, rect);
            gizmo::names(ui, cx);
        }
    }
}
impl Viewport {
    /// Das Spiel zeichnet in der Größe des Bereichs. Beim Ziehen am Rand wartet das, bis die Größe steht
    fn fit(&mut self, ui: &Ui, cx: &mut Cx, rect: Rect) {
        let k = ui.pixels_per_point();
        let want = [rect.width() * k, rect.height() * k].map(|v| (v.round() as u32).max(64));
        let l = &mut cx.ed.look;
        if want == l.size {
            self.wish = None;
            return;
        }
        let (size, since) = *self.wish.get_or_insert((want, Instant::now()));
        if size != want {
            self.wish = Some((want, Instant::now()));
        } else if since.elapsed().as_millis() > 110 || l.size == [0; 2] {
            (l.size, self.wish) = (want, None);
        }
        ui.ctx().request_repaint();
    }
    fn playing(&mut self, ui: &mut Ui, cx: &mut Cx, r: &egui::Response) {
        let p = &mut cx.ed.play;
        if r.clicked() && !p.captured && p.mode == crate::play::Mode::Running {
            p.captured = true;
        }
        let edge = if p.mode == crate::play::Mode::Paused { theme::WARN } else { theme::GOOD };
        let line = egui::Stroke::new(2.0, edge.gamma_multiply(0.8));
        ui.painter().rect_stroke(r.rect.shrink(1.0), 0.0, line, egui::StrokeKind::Inside);
        if let Some(e) = &p.error {
            ui.painter().rect_filled(r.rect, 0.0, theme::shade(150));
            theme::widgets::empty(ui, icons::WARNING, "The script stopped with an error. Click to see the line", e);
            if r.clicked()
                && let Some(at) = crate::console::place(e)
            {
                p.captured = false;
                crate::code::go(cx, &at);
            }
        }
    }
}
/// Beim Spielen wurde etwas geändert: behalten oder verwerfen?
fn played(ui: &mut Ui, cx: &mut Cx, r: Rect) {
    // Seit dem Anhalten kam etwas dazu oder ging zurück: Verwerfen träfe jetzt die falschen Schritte
    if cx.ed.docs.p.step_id() != cx.ed.play.last {
        cx.ed.play.fresh = 0;
    }
    let n = cx.ed.play.fresh;
    if n == 0 {
        return;
    }
    let at = Rect::from_center_size(pos2(r.center().x, r.bottom() - 36.0), egui::vec2(430.0, 40.0));
    let line = egui::Stroke::new(1.0, theme::ACCENT_DIM);
    ui.painter().rect(at, 8.0, theme::POPUP, line, egui::StrokeKind::Inside);
    let row = egui::Layout::left_to_right(egui::Align::Center);
    ui.scope_builder(egui::UiBuilder::new().max_rect(at.shrink2(egui::vec2(12.0, 5.0))).layout(row), |ui| {
        let what = if n == 1 { "One change".into() } else { format!("{n} changes") };
        ui.label(format!("{}  {what} made while playing", icons::PENCIL_SIMPLE));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let keep = egui::RichText::new("Keep").color(theme::ON_ACCENT);
            if ui.add(egui::Button::new(keep).fill(theme::ACCENT)).clicked() {
                cx.ed.play.fresh = 0;
            }
            if ui.button("Discard").clicked() {
                (0..n).for_each(|_| drop(cx.ed.docs.p.undo()));
                cx.ed.play.fresh = 0;
            }
        });
    });
}
/// Die Szene passt nicht zum Text: sagen, warum
fn problem(ui: &Ui, cx: &mut Cx, r: Rect) {
    let Some(t) = &cx.ed.problem else { return };
    let place = crate::console::place(t);
    let text = format!("{}  {t}", icons::WARNING);
    let job = ui.painter().layout(text, egui::FontId::proportional(12.5), theme::BRIGHT, (r.width() - 120.0).max(80.0));
    let size = job.size() + egui::vec2(24.0, 14.0);
    let at = Rect::from_min_size(pos2(r.center().x - size.x / 2.0, r.bottom() - size.y - 14.0), size);
    let line = egui::Stroke::new(1.0, theme::BAD);
    ui.painter().rect(at, 6.0, theme::POPUP.gamma_multiply(0.96), line, egui::StrokeKind::Inside);
    ui.painter().galley(at.min + egui::vec2(12.0, 7.0), job, theme::BRIGHT);
    if let Some(p) = place {
        cx.ed.look.over.push(at);
        let hit = ui.interact(at, ui.scope_id().with("problem"), egui::Sense::click());
        hit.named(egui::Role::Alert, t);
        if hit.on_hover_text("Show this place").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            crate::code::go(cx, &p);
        }
    }
}
/// Erste Fläche senkrecht unter einem Punkt
pub fn below(cx: &Cx, p: glam::Vec3, own: &std::collections::HashSet<u32>) -> Option<glam::Vec3> {
    surface::ray(cx, p, glam::Vec3::NEG_Y, own).map(|h| h.pos)
}
/// Das Spiel ließ sich nicht laden: warum, statt für immer auf das Bild zu warten
fn failed(ui: &Ui, r: Rect, e: &str) {
    let (p, wide) = (ui.painter().with_clip_rect(r), (r.width() - 60.0).clamp(80.0, 720.0));
    let text = |t: &str, size: f32, ink| p.layout(t.into(), egui::FontId::proportional(size), ink, wide);
    let all = [
        text(icons::WARNING, 30.0, theme::BAD),
        text("The game could not be loaded", 15.0, theme::BRIGHT),
        text(e, 12.5, theme::TEXT),
        text(
            "As soon as a file of the game changes, it is tried again. The console has every message.",
            11.5,
            theme::WEAK,
        ),
    ];
    let high: f32 = all.iter().map(|g| g.size().y + 10.0).sum();
    let mut y = (r.center().y - high / 2.0).max(r.top() + 10.0);
    for g in all {
        let (at, down) = (pos2(r.center().x - g.size().x / 2.0, y), g.size().y + 10.0);
        p.galley(at, g, theme::TEXT);
        y += down;
    }
}
/// Wie weit das Laden ist
fn progress() -> String {
    const STAGES: [&str; 5] =
        ["Graphics card", "Preparing shaders", "Loading models", "Loading textures", "Building the world"];
    let (s, share) = skald_render::LOAD.get();
    format!("{}  {:.0} %", STAGES[(s as usize).min(4)], share * 100.0)
}
