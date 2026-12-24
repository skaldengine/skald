//! Fenster zum Aussuchen: Ordner durchsehen, eine Datei anklicken oder den ganzen Ordner nehmen.
use super::known;
use crate::{
    editor::Cx,
    theme::{self, icons, strong},
};
use egui::{
    Align, Align2, Button, Context, Frame, Id, Key, Layout, Margin, Order, RichText, ScrollArea, Stroke, TextEdit, Ui,
    vec2,
};
use std::path::{Path, PathBuf};

pub struct Pick {
    /// Wie es im Feld steht, während jemand tippt
    path: String,
    options: String,
    /// Ordner, dem die Liste gehört
    dir: PathBuf,
    folders: Vec<String>,
    files: Vec<String>,
}
enum Hit {
    /// Diesen Ordner zeigen
    Go(PathBuf),
    /// Das hier holen
    Take(PathBuf),
    Close,
}
impl Pick {
    /// Beim ersten Mal dort, wo Heruntergeladenes liegt
    pub fn open(last: Option<PathBuf>) -> Self {
        let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from);
        let down = home.as_ref().map(|h| h.join("Downloads"));
        let dir = [last, down, home].into_iter().flatten().find(|d| d.is_dir()).unwrap_or_else(|| ".".into());
        let mut p = Self { path: String::new(), options: String::new(), dir, folders: vec![], files: vec![] };
        p.list();
        p
    }
    fn list(&mut self) {
        self.path = self.dir.to_string_lossy().into_owned();
        (self.folders, self.files) = (vec![], vec![]);
        for e in std::fs::read_dir(&self.dir).into_iter().flatten().flatten() {
            let (p, n) = (e.path(), e.file_name().to_string_lossy().into_owned());
            if n.starts_with('.') || n.starts_with('$') {
                continue;
            }
            if p.is_dir() {
                self.folders.push(n);
            } else if known(&p) {
                self.files.push(n);
            }
        }
        self.folders.sort_by_key(|n| n.to_lowercase());
        self.files.sort_by_key(|n| n.to_lowercase());
    }
    fn ui(&mut self, ui: &mut Ui) -> Option<Hit> {
        let mut hit = None;
        ui.set_width(520.0);
        ui.label(strong("Import models").size(14.0).color(theme::BRIGHT));
        ui.add_space(4.0);
        let r = ui.add(field(&mut self.path));
        if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
            let p = PathBuf::from(self.path.trim().trim_matches('"'));
            hit = if p.is_dir() { Some(Hit::Go(p)) } else { p.is_file().then_some(Hit::Take(p)) };
        }
        ui.add_space(4.0);
        // Die Knöpfe darunter müssen auch in einem niedrigen Fenster zu sehen sein
        let high = (ui.ctx().content_rect().height() - 230.0).clamp(120.0, 320.0);
        ScrollArea::vertical().max_height(high).auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            let up = self.dir.parent().map(Path::to_path_buf);
            if let Some(up) = up.filter(|_| row(ui, icons::ARROW_UP, "..", theme::WEAK)) {
                hit = Some(Hit::Go(up));
            }
            for n in &self.folders {
                if row(ui, icons::FOLDER, n, theme::WEAK) {
                    hit = Some(Hit::Go(self.dir.join(n)));
                }
            }
            for n in &self.files {
                if row(ui, icons::CUBE, n, theme::ACCENT) {
                    hit = Some(Hit::Take(self.dir.join(n)));
                }
            }
            if self.files.is_empty() {
                let t = format!("No models here. The import reads {}, .bvh and .vrma", skald_read::endings());
                ui.label(RichText::new(t).size(11.5).color(theme::FAINT));
            }
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Options").size(12.0).color(theme::WEAK));
            ui.add(field(&mut self.options).hint_text("for example --scale 0.01 --split"));
        });
        ui.add_space(6.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let n = self.files.len();
            let text = RichText::new("Import this folder").color(theme::ON_ACCENT);
            let all = Button::new(text).fill(theme::ACCENT).min_size(vec2(140.0, 26.0));
            let tip = "Every model in it and in the folders below";
            if ui.add_enabled(n > 0 || !self.folders.is_empty(), all).on_hover_text(tip).clicked() {
                hit = Some(Hit::Take(self.dir.clone()));
            }
            if ui.add(Button::new("Close").min_size(vec2(84.0, 26.0))).clicked() {
                hit = Some(Hit::Close);
            }
            ui.label(RichText::new("Files can also be dropped into the window").size(11.5).color(theme::FAINT));
        });
        hit
    }
}
fn field(t: &mut String) -> TextEdit<'_> {
    TextEdit::singleline(t).desired_width(f32::INFINITY).margin(Margin::symmetric(8, 5))
}
fn row(ui: &mut Ui, icon: &str, text: &str, ink: egui::Color32) -> bool {
    let t =
        RichText::new(format!("{icon}  {text}")).size(12.5).color(if ink == theme::ACCENT { ink } else { theme::TEXT });
    ui.add(Button::new(t).frame(false).truncate()).clicked()
}
pub fn ui(ctx: &Context, cx: &mut Cx) {
    let Some(mut p) = cx.ed.import.pick.take() else { return };
    let mut hit = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)).then_some(Hit::Close);
    let area =
        egui::Area::new(Id::unique("import")).order(Order::Foreground).anchor(Align2::CENTER_TOP, vec2(0.0, 90.0));
    area.show(ctx, |ui| {
        let f = Frame::new().fill(theme::POPUP).corner_radius(10).stroke(Stroke::new(1.0, theme::EDGE));
        f.shadow(ui.visuals().window_shadow)
            .inner_margin(Margin::same(14))
            .show(ui, |ui| hit = hit.take().or(p.ui(ui)));
    });
    match hit {
        Some(Hit::Go(d)) => {
            p.dir = d;
            p.list();
        }
        Some(Hit::Take(d)) => {
            cx.ed.import.last = Some(p.dir.clone());
            return cx.ed.import.add(&d, &p.options);
        }
        Some(Hit::Close) => {
            cx.ed.import.last = Some(p.dir);
            return;
        }
        None => {}
    }
    cx.ed.import.pick = Some(p);
}
