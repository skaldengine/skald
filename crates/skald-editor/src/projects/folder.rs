use crate::theme::{self, icons, strong};
use egui::{
    Align, Align2, Button, Color32, Context, Frame, Id, Key, Layout, Margin, Order, RichText, ScrollArea, Stroke,
    TextEdit, Ui, vec2,
};
use skald_files::{is_game, personal};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Goal {
    Project,
    Place,
}
pub struct Pick {
    goal: Goal,
    path: String,
    dir: PathBuf,
    folders: Vec<(String, bool)>,
    problem: Option<String>,
    marks: Vec<(String, PathBuf)>,
}
pub enum Hit {
    Take(PathBuf),
    Close,
}
impl Pick {
    pub fn open(goal: Goal, at: &Path) -> Self {
        let home = std::env::home_dir();
        let dir = at.ancestors().find(|d| d.is_dir()).map(Path::to_path_buf).or_else(|| home.clone());
        let named = |n: &str, p: PathBuf| (n.to_string(), p);
        let mut marks: Vec<_> = home.into_iter().map(|h| named("Home", h)).collect();
        let own = personal::projects();
        if own.is_dir() {
            marks.push(named("Projects", own));
        }
        for d in personal::drives() {
            let n = d.to_string_lossy().trim_end_matches('\\').to_string();
            marks.push((n, d));
        }
        let dir = dir.unwrap_or_else(|| ".".into());
        let mut p = Self { goal, path: String::new(), dir, folders: vec![], problem: None, marks };
        p.list();
        p
    }
    fn go(&mut self, d: PathBuf) {
        self.dir = d;
        self.list();
    }
    fn list(&mut self) {
        self.path = self.dir.to_string_lossy().into_owned();
        (self.folders, self.problem) = (vec![], None);
        let all = match std::fs::read_dir(&self.dir) {
            Ok(a) => a,
            Err(e) => {
                self.problem = Some(format!("This folder cannot be opened: {e}"));
                return;
            }
        };
        for e in all.flatten() {
            let (p, n) = (e.path(), e.file_name().to_string_lossy().into_owned());
            if !n.starts_with(['.', '$']) && p.is_dir() {
                self.folders.push((n, is_game(&p)));
            }
        }
        self.folders.sort_by_key(|(n, game)| (!game, n.to_lowercase()));
    }
    fn typed(&mut self) -> Option<Hit> {
        let p = PathBuf::from(self.path.trim().trim_matches('"'));
        let p = if p.ends_with("game.toml") { p.parent().map(Path::to_path_buf).unwrap_or(p) } else { p };
        if self.goal == Goal::Project && is_game(&p) {
            return Some(Hit::Take(p));
        }
        if p.is_dir() {
            self.go(p);
        } else {
            self.problem = Some("There is no such folder".into());
        }
        None
    }
    fn ui(&mut self, ui: &mut Ui) -> Option<Hit> {
        let (mut hit, mut to) = (None, None);
        ui.set_width(560.0);
        let title = if self.goal == Goal::Project { "Open a project" } else { "Folder for the project" };
        ui.label(strong(title).size(14.0).color(theme::bright()));
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for (n, p) in &self.marks {
                if ui.add(Button::new(RichText::new(n).size(12.0))).clicked() {
                    to = Some(p.clone());
                }
            }
        });
        ui.add_space(2.0);
        let field = TextEdit::singleline(&mut self.path).desired_width(f32::INFINITY).margin(Margin::symmetric(8, 5));
        let r = ui.add(field);
        if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            hit = self.typed();
        }
        ui.add_space(4.0);
        let high = (ui.ctx().content_rect().height() - 220.0).clamp(120.0, 340.0);
        ScrollArea::vertical().max_height(high).min_scrolled_height(high).auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            let up = self.dir.parent().map(Path::to_path_buf);
            if let Some(up) = up.filter(|_| row(ui, icons::ARROW_UP, "..", theme::weak())) {
                to = Some(up);
            }
            for (n, game) in &self.folders {
                let (icon, ink) =
                    if *game { (icons::GAME_CONTROLLER, theme::accent()) } else { (icons::FOLDER, theme::text()) };
                if row(ui, icon, n, ink) {
                    let p = self.dir.join(n);
                    match self.goal {
                        Goal::Project if *game => hit = Some(Hit::Take(p)),
                        _ => to = Some(p),
                    }
                }
            }
            if let Some(p) = &self.problem {
                ui.label(RichText::new(p).size(12.0).color(theme::bad()));
            } else if self.folders.is_empty() {
                ui.label(RichText::new("No folders in here").size(11.5).color(theme::faint()));
            }
        });
        ui.add_space(6.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let (text, on, tip) = match self.goal {
                Goal::Project => ("Open this project", is_game(&self.dir), "A project is a folder with a game.toml"),
                Goal::Place => ("Use this folder", self.dir.is_dir(), "The project gets a folder of its own in it"),
            };
            let ink = if on { theme::on_accent() } else { theme::weak() };
            let b = Button::new(RichText::new(text).color(ink)).min_size(vec2(140.0, 26.0));
            let b = if on { b.fill(theme::accent()) } else { b };
            if ui.add_enabled(on, b).on_hover_text(tip).on_disabled_hover_text(tip).clicked() {
                hit = Some(Hit::Take(self.dir.clone()));
            }
            if ui.add(Button::new("Cancel").min_size(vec2(84.0, 26.0))).clicked() {
                hit = Some(Hit::Close);
            }
            if self.goal == Goal::Project {
                let t = format!("{}  marks a project, a click opens it", icons::GAME_CONTROLLER);
                ui.label(RichText::new(t).size(11.5).color(theme::faint()));
            }
        });
        if let Some(d) = to.filter(|_| hit.is_none()) {
            self.go(d);
        }
        hit
    }
}
fn row(ui: &mut Ui, icon: &str, text: &str, ink: Color32) -> bool {
    let t = RichText::new(format!("{icon}  {text}")).size(12.5).color(ink);
    ui.add(Button::new(t).frame(false).truncate()).clicked()
}
pub fn ui(ctx: &Context, pick: &mut Option<Pick>) -> Option<PathBuf> {
    let p = pick.as_mut()?;
    let mut hit = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)).then_some(Hit::Close);
    crate::question::shade(ctx, "folder shade");
    let area = egui::Area::new(Id::unique("folder")).order(Order::Tooltip);
    area.anchor(Align2::CENTER_CENTER, vec2(0.0, -20.0)).show(ctx, |ui| {
        let f = Frame::new().fill(theme::popup()).corner_radius(12).stroke(Stroke::new(1.0, theme::rim()));
        f.shadow(ui.visuals().window_shadow).inner_margin(Margin::same(14)).show(ui, |ui| {
            hit = hit.take().or(p.ui(ui));
        });
    });
    let hit = hit?;
    *pick = None;
    match hit {
        Hit::Take(p) => Some(p),
        Hit::Close => None,
    }
}
