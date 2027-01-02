use crate::named::Named;
use crate::{
    asset::{Asset, AssetKind},
    editor::Cx,
    lens::Lens,
    paint::PREVIEW,
    theme,
};
use egui::{Color32, ColorImage, Id, Rect, Sense, TextureHandle, TextureId, TextureOptions, Ui, Vec2, pos2, vec2};
use glam::Vec3;
use std::sync::Arc;

#[derive(Clone, PartialEq, Debug)]
pub struct Want {
    pub asset: Asset,
    pub pose: Option<Pose>,
    pub beside: Option<(Pose, f32)>,
    pub run: Run,
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
    pub size: u32,
    pub trial: Option<Arc<Trial>>,
}
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Trial {
    pub scene: String,
    pub materials: String,
    pub effect: String,
    pub alive: bool,
}
pub const TRIAL: &str = "editor_trial";
pub const BALL: &str = "editor_studio_ball";
pub const CUBE: &str = "editor_studio_cube";
pub const GROUND: &str = "editor_studio_ground";
impl Want {
    pub fn runs(&self) -> bool {
        let alive = self.asset.kind == AssetKind::Effect || self.trial.as_ref().is_some_and(|t| t.alive);
        alive && self.run.speed > 0.0
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Run {
    pub nr: u32,
    pub speed: f32,
    pub only: Option<usize>,
}
impl Default for Run {
    fn default() -> Self {
        Self { nr: 0, speed: 1.0, only: None }
    }
}
#[derive(Clone, PartialEq, Debug)]
pub struct Pose {
    pub clip: String,
    pub t: f32,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct View {
    pub pos: Vec3,
    pub target: Vec3,
    pub fov: f32,
}
#[derive(Default)]
pub struct Preview {
    pub want: Option<Want>,
    pub shown: Option<Asset>,
    pub view: Option<View>,
    pub still: Option<Still>,
}
#[derive(Clone)]
pub struct Still {
    pub want: Want,
    pub revision: u64,
    pub image: Arc<ColorImage>,
}
#[derive(Clone, Copy)]
struct Turn {
    yaw: f32,
    pitch: f32,
    zoom: f32,
}

const SHOWN: f64 = 8.0;

pub fn ui(ui: &mut Ui, cx: &mut Cx, asset: &Asset, rect: Rect) {
    let mut run = Run::default();
    if asset.kind == AssetKind::Effect {
        run.speed = tired(ui, &asset.name, rect);
    }
    show(ui, cx, plain(asset, run), rect);
}
pub fn trial(ui: &mut Ui, cx: &mut Cx, kind: AssetKind, t: Trial, (key, paused): (&str, bool), rect: Rect) {
    let speed = if paused { 0.0 } else { tired(ui, key, rect) };
    let asset = Asset { kind, name: TRIAL.into() };
    let run = Run { speed, ..Default::default() };
    show(ui, cx, Want { trial: Some(Arc::new(t)), ..plain(&asset, run) }, rect);
}
fn tired(ui: &Ui, key: &str, rect: Rect) -> f32 {
    let id = ui.scope_id().with(("since", key));
    let now = ui.input(|i| i.time);
    let since = ui.data(|d| d.get_temp(id)).filter(|_| !ui.rect_contains_pointer(rect)).unwrap_or(now);
    ui.data_mut(|d| d.insert_temp(id, since));
    if now - since < SHOWN { 1.0 } else { 0.0 }
}
pub fn posed(
    ui: &mut Ui,
    cx: &mut Cx,
    asset: &Asset,
    pose: Pose,
    beside: Option<(Pose, f32)>,
    r: Rect,
) -> Option<Lens> {
    let w = Want { pose: Some(pose), beside, ..plain(asset, Run::default()) };
    let rect = show(ui, cx, w, r);
    let p = &cx.ed.preview;
    let there = p.shown.as_ref() == Some(asset) || p.still.as_ref().is_some_and(|s| s.want.asset == *asset);
    p.view.filter(|_| there).map(|v| Lens::new(v, rect))
}
fn plain(asset: &Asset, run: Run) -> Want {
    let asset = asset.clone();
    Want { asset, pose: None, beside: None, run, yaw: 0.0, pitch: 0.0, zoom: 1.0, size: 0, trial: None }
}
pub fn running(ui: &mut Ui, cx: &mut Cx, asset: &Asset, run: Run, rect: Rect) {
    show(ui, cx, plain(asset, run), rect);
}
fn show(ui: &mut Ui, cx: &mut Cx, want: Want, rect: Rect) -> Rect {
    let asset = &want.asset.clone();
    let rect = Rect::from_center_size(rect.center(), Vec2::splat(rect.width().min(rect.height())));
    let id = ui.scope_id().with(("preview", &asset.name));
    let r = ui.interact(rect, id, Sense::click_and_drag());
    r.named(egui::Role::Canvas, &format!("Preview of {}", asset.name));
    let yaw = if asset.kind == AssetKind::Character { 148.0 } else { -32.0 };
    let usual = Turn { yaw, pitch: if asset.kind == AssetKind::Effect { 10.0 } else { 18.0 }, zoom: 1.0 };
    let mut t = ui.data(|d| d.get_temp(id)).unwrap_or(usual);
    let d = r.drag_delta();
    t.yaw -= d.x * 0.5;
    t.pitch = (t.pitch + d.y * 0.4).clamp(-15.0, 88.0);
    if r.hovered() {
        let wheel = ui.input(|i| i.smooth_scroll_delta().y);
        t.zoom = (t.zoom * (-wheel * 0.003).exp()).clamp(0.25, 3.0);
    }
    if r.double_clicked() {
        t = usual;
    }
    ui.data_mut(|m| m.insert_temp(id, t));
    let size = ((rect.width() * ui.pixels_per_point()) as u32).clamp(128, 1024) / 8 * 8;
    let want = Want { yaw: t.yaw, pitch: t.pitch, zoom: t.zoom, size, ..want };
    if want.runs() {
        ui.ctx().request_repaint();
    }
    cx.ed.preview.want = Some(want);
    ui.painter().rect_filled(rect, 6.0, theme::well());
    if let Some(tex) = texture(ui, &cx.ed.preview, asset) {
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        ui.painter().add(egui::epaint::RectShape::filled(rect, 6.0, Color32::WHITE).with_texture(tex, uv));
    } else {
        let at = Rect::from_center_size(rect.center(), vec2(22.0, 22.0));
        egui::Spinner::new().color(theme::weak()).paint_at(ui, at);
        ui.ctx().request_repaint();
    }
    r.on_hover_cursor(egui::CursorIcon::Grab);
    rect
}
fn texture(ui: &Ui, p: &Preview, asset: &Asset) -> Option<TextureId> {
    if p.shown.as_ref() == Some(asset) {
        return Some(PREVIEW);
    }
    let s = p.still.as_ref().filter(|s| s.want.asset == *asset)?;
    let id = Id::unique("still preview");
    let old = ui.data(|d| d.get_temp::<(Arc<ColorImage>, TextureHandle)>(id));
    let old = old.filter(|o| Arc::ptr_eq(&o.0, &s.image));
    let (_, t) = old.unwrap_or_else(|| {
        let t = (s.image.clone(), ui.ctx().load_texture("preview", s.image.clone(), TextureOptions::LINEAR));
        ui.data_mut(|d| d.insert_temp(id, t.clone()));
        t
    });
    Some(t.id())
}
