//! Startseite: der Rabe, das Spiel, seine Szenen mit Bild, erste Schritte und die wichtigsten Tasten.
use crate::named::Named;
use crate::{
    action,
    editor::{Ask, Cx},
    panel::{Home, Panel, PanelInfo},
    pictures,
    theme::{self, icons, logo, widgets},
};
use egui::{Align2, Color32, CornerRadius, FontId, Rect, RichText, ScrollArea, Sense, Stroke, Ui, vec2};
use skald_core::files::Workspace;
use std::{
    collections::HashMap,
    path::PathBuf,
    time::{Duration, Instant, SystemTime},
};

pub const PANEL: PanelInfo = PanelInfo {
    id: "start",
    title: "Start",
    icon: icons::HOUSE,
    help: "The scenes of the game, first steps and the most important keys",
    home: Home::Hidden,
    actions: &[],
    make: || Box::new(Start::default()),
};
const CARD: f32 = 232.0;
/// Was man in der ersten Stunde braucht. Mit Kennung: die Taste aus der Belegung
const KEYS: &[(&str, &str)] = &[
    ("right mouse + W A S D", "Fly, the wheel changes the speed"),
    ("click, drag a frame", "Select, with Ctrl more"),
    ("tool.move", "Move. E turns, R sizes, Q only selects"),
    ("view.focus", "Look at the selection"),
    ("edit.twice", "Duplicate"),
    ("edit.undo", "Undo, however far back"),
    ("play.start", "Play, and stop: everything is as it was"),
    ("play.pause", "Pause, and go on"),
    ("palette", "Search commands, things, scenes and files"),
    ("manual.about", "Explain the selection"),
];

struct Scene {
    name: String,
    /// Erste Zeile der Datei, wenn sie ein Kommentar ist
    about: String,
    picture: Option<PathBuf>,
    written: Option<SystemTime>,
}
#[derive(Default)]
struct Start {
    title: String,
    scenes: Vec<Scene>,
    read: Option<Instant>,
    game: String,
}
impl Panel for Start {
    fn margin(&self) -> i8 {
        0
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if self.game != cx.ed.game || self.read.is_none_or(|t| t.elapsed() > Duration::from_secs(3)) {
            self.look(&cx.ed.root, &cx.ed.game);
        }
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let wide = (ui.available_width() - 48.0).min(1180.0);
            let left = ((ui.available_width() - wide) / 2.0).max(16.0);
            ui.horizontal_top(|ui| {
                ui.add_space(left);
                ui.vertical(|ui| {
                    ui.set_width(wide);
                    ui.add_space(26.0);
                    self.head(ui, cx);
                    ui.add_space(22.0);
                    head_line(ui, "Scenes");
                    self.cards(ui, cx, wide);
                    ui.add_space(20.0);
                    head_line(ui, "Good to know");
                    keys(ui, cx, wide);
                    ui.add_space(18.0);
                    let v = format!("Skald {}  ·  games are text files", env!("CARGO_PKG_VERSION"));
                    ui.label(RichText::new(v).size(11.5).color(theme::FAINT));
                    ui.add_space(24.0);
                });
            });
        });
    }
}
fn head_line(ui: &mut Ui, t: &str) {
    ui.label(theme::strong(t).size(15.0).color(theme::BRIGHT));
    ui.add_space(6.0);
}
impl Start {
    fn look(&mut self, root: &Workspace, game: &str) {
        let dir = root.game(game);
        let toml = |f: &str| std::fs::read_to_string(dir.join(f)).ok().and_then(|t| t.parse::<toml::Table>().ok());
        let title = toml("game.toml").and_then(|t| Some(t.get("title")?.as_str()?.to_string()));
        let shots = shots(&toml("pictures.toml").unwrap_or_default());
        let own = root.join("cache/editor").join(game).join("scenes");
        let files = std::fs::read_dir(dir.join("scenes")).into_iter().flatten().flatten().map(|f| f.path());
        let mut all: Vec<Scene> = files
            .filter(|p| p.extension().is_some_and(|e| e == "toml"))
            .filter_map(|p| {
                let name = p.file_stem()?.to_str()?.to_string();
                let text = std::fs::read_to_string(&p).unwrap_or_default();
                let about = text.lines().next().and_then(|l| l.strip_prefix('#')).unwrap_or_default();
                // Das eigene Bild ist neuer als das Prüfbild, denn es entsteht bei jedem Verlassen der Szene
                let shot = shots.get(&name).map(|s| dir.join("pictures").join(format!("{s}.png")));
                let picture = [Some(own.join(format!("{name}.png"))), shot].into_iter().flatten().find(|p| p.is_file());
                Some(Scene { about: about.trim().into(), picture, written: pictures::written(&p), name })
            })
            .collect();
        all.sort_by_key(|s| std::cmp::Reverse(s.written));
        *self =
            Self { title: title.unwrap_or(game.into()), scenes: all, read: Some(Instant::now()), game: game.into() };
    }
    fn head(&self, ui: &mut Ui, cx: &mut Cx) {
        ui.horizontal(|ui| {
            logo::show(ui, 92.0);
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.add_space(8.0);
                ui.label(theme::strong(&self.title).size(28.0).color(theme::BRIGHT));
                // Ein Spiel für sich ist selbst der Arbeitsordner, dann hilft nur der ganze Weg
                let dir = cx.ed.root.game(&self.game);
                let short = dir.strip_prefix(&*cx.ed.root).ok().filter(|p| !p.as_os_str().is_empty());
                let at = short.unwrap_or(&dir).to_string_lossy().replace('\\', "/");
                ui.label(RichText::new(at).size(12.0).color(theme::WEAK));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if main_button(ui, icons::FOOTPRINTS, "First steps", true).clicked() {
                        cx.ed.run("tour.start");
                    }
                    if main_button(ui, icons::BOOK_OPEN_TEXT, "Manual", false).clicked() {
                        cx.ed.explain("editor");
                    }
                    if main_button(ui, icons::FILE_PLUS, "New scene", false).clicked() {
                        cx.ed.run("file.scene");
                    }
                    if main_button(ui, icons::PLAY, "Play", false).clicked() {
                        cx.ed.show.push("viewport".into());
                        cx.ed.run("play.start");
                    }
                });
            });
        });
    }
    fn cards(&self, ui: &mut Ui, cx: &mut Cx, wide: f32) {
        let gap = 12.0;
        let n = (((wide + gap) / (CARD + gap)) as usize).max(1);
        let size = vec2((wide + gap) / n as f32 - gap, 0.0);
        let size = vec2(size.x.min(CARD * 1.5), size.x.min(CARD * 1.5) * 9.0 / 16.0 + 46.0);
        ui.spacing_mut().item_spacing = vec2(gap, gap);
        for row in self.scenes.chunks(n) {
            ui.horizontal(|ui| row.iter().for_each(|s| card(ui, cx, s, size)));
        }
    }
}
fn card(ui: &mut Ui, cx: &mut Cx, s: &Scene, size: egui::Vec2) {
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.named(egui::Role::Cell, &s.name).on(cx.ed.docs.scene == s.name);
    if !ui.is_rect_visible(r) {
        return;
    }
    let on = cx.ed.docs.scene == s.name;
    let line = match (on, resp.hovered()) {
        (true, _) => theme::ACCENT,
        (_, true) => theme::EDGE,
        _ => theme::LINE,
    };
    let pic = Rect::from_min_size(r.min, vec2(size.x, size.x * 9.0 / 16.0));
    ui.painter().rect_filled(r, 7.0, if resp.hovered() { theme::HOVER } else { theme::RAISED });
    let ctx = ui.ctx().clone();
    match s.picture.as_ref().and_then(|p| cx.ed.pictures.get(&ctx, p, 512)) {
        Some(t) => pictures::cover_round(ui, &t, pic, CornerRadius { nw: 7, ne: 7, sw: 0, se: 0 }),
        None => {
            let font = FontId::proportional(36.0);
            ui.painter().text(pic.center(), Align2::CENTER_CENTER, icons::FILM_SLATE, font, theme::EDGE);
        }
    }
    ui.painter().rect_stroke(r, 7.0, Stroke::new(1.0, line), egui::StrokeKind::Inside);
    let w = size.x - 20.0;
    let name = widgets::cut(ui, &s.name, 13.5, theme::BRIGHT, w - 70.0);
    ui.painter().galley(pic.left_bottom() + vec2(10.0, 6.0), name, theme::BRIGHT);
    let when = s.written.and_then(|t| t.elapsed().ok()).map(|d| ago(d.as_secs())).unwrap_or_default();
    let (at, font) = (pic.right_bottom() + vec2(-10.0, 8.0), FontId::proportional(11.0));
    ui.painter().text(at, Align2::RIGHT_TOP, if on { "open".into() } else { when }, font, theme::FAINT);
    let about = widgets::cut(ui, &s.about, 11.0, theme::WEAK, w);
    ui.painter().galley(pic.left_bottom() + vec2(10.0, 25.0), about, theme::WEAK);
    let resp = if s.about.is_empty() { resp } else { resp.on_hover_text(&s.about) };
    if resp.clicked() {
        cx.ed.show.push("viewport".into());
        if !on {
            cx.ed.ask(Ask::Scene(s.name.clone()));
        }
    }
}
fn keys(ui: &mut Ui, cx: &Cx, wide: f32) {
    let two = wide > 700.0;
    let w = if two { wide / 2.0 - 8.0 } else { wide };
    ui.spacing_mut().item_spacing = vec2(8.0, 4.0);
    for row in KEYS.chunks(if two { 2 } else { 1 }) {
        ui.horizontal(|ui| {
            for (key, text) in row {
                let key = action::find(key).map_or(key.to_string(), |a| cx.ed.keys.text(a));
                let (r, resp) = ui.allocate_exact_size(vec2(w, 26.0), Sense::hover());
                resp.says(&format!("{key}: {text}"));
                let t = widgets::cut(ui, &key, 12.0, theme::CODE, 170.0);
                let cap = Rect::from_min_size(r.min + vec2(0.0, 2.0), vec2(t.size().x + 16.0, 22.0));
                ui.painter().rect_filled(cap, 4.0, theme::RAISED);
                ui.painter().galley(cap.min + vec2(8.0, 11.0 - t.size().y / 2.0), t, theme::CODE);
                let at = r.left_center() + vec2(196.0, 0.0);
                ui.painter().text(at, Align2::LEFT_CENTER, *text, FontId::proportional(12.5), theme::TEXT);
            }
        });
    }
}
/// Großer Knopf mit Symbol
pub fn main_button(ui: &mut Ui, icon: &str, text: &str, first: bool) -> egui::Response {
    let ink = if first { theme::ON_ACCENT } else { theme::TEXT };
    let b = egui::Button::new(RichText::new(format!("{icon}   {text}")).size(13.5).color(ink));
    let b = if first { b.fill(theme::ACCENT).stroke(Stroke::new(1.0, Color32::TRANSPARENT)) } else { b };
    ui.add(b.min_size(vec2(0.0, 30.0)))
}
/// Szene → erstes Prüfbild davon
fn shots(t: &toml::Table) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for p in t.get("picture").and_then(|p| p.as_array()).into_iter().flatten() {
        let get = |k: &str| p.get(k).and_then(|v| v.as_str()).map(String::from);
        if let (Some(s), Some(n)) = (get("scene"), get("name")) {
            out.entry(s).or_insert(n);
        }
    }
    out
}
/// `5 min ago`
pub fn ago(secs: u64) -> String {
    match secs {
        0..60 => "just now".into(),
        60..3600 => format!("{} min ago", secs / 60),
        3600..86_400 => format!("{} h ago", secs / 3600),
        86_400..172_800 => "yesterday".into(),
        _ => format!("{} days ago", secs / 86_400),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_scene_shows_its_first_picture() {
        let t = "[[picture]]\nname='a'\nscene='x'\n[[picture]]\nname='b'\nscene='x'".parse().unwrap();
        assert_eq!(shots(&t)["x"], "a");
        assert_eq!([ago(5), ago(130), ago(90_000)], ["just now", "2 min ago", "yesterday"]);
    }
}
