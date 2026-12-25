//! Neues Projekt: Art, Name, Ordner. Angelegt wird auf einem Thread mit dem, was auch `skald new` benutzt.
use super::{
    Shelf,
    cards::{self, Tile},
    folder::{self, Goal, Pick},
};
use crate::named::Named;
use crate::theme::{self, icons, strong};
use anyhow::{Context, Result};
use egui::{Button, Key, Margin, ProgressBar, Response, RichText, ScrollArea, TextEdit, Ui, vec2};
use skald_start::{DEFAULT, KINDS, NewGame, name_ok, progress, slug};
use std::{
    path::{Path, PathBuf},
    thread::JoinHandle,
    time::{Duration, Instant},
};

/// So oft wird auf der Platte nachgesehen, ob der Name noch frei ist
const AGAIN: Duration = Duration::from_millis(700);

pub struct Form {
    kind: usize,
    name: String,
    /// Ordner, in den der des Projekts kommt
    at: String,
    pick: Option<Pick>,
    run: Option<Run>,
    /// Was an Name und Ordner nicht geht, für welchen Stand und wann nachgesehen
    checked: Option<(String, Result<PathBuf, String>, Instant)>,
    problem: Option<String>,
    fresh: bool,
}
struct Run {
    /// Zähler beim Start, Schritte bis zum Ende
    from: usize,
    all: usize,
    title: String,
    job: JoinHandle<Result<PathBuf>>,
}
impl Form {
    pub fn new(shelf: &Shelf) -> Self {
        let at = &shelf.projects;
        let free = |n: &String| !at.join(n).exists();
        let name = (1..100).map(|i| if i == 1 { "mygame".into() } else { format!("mygame{i}") }).find(free);
        Self {
            kind: KINDS.iter().position(|k| k.name == DEFAULT).unwrap_or(0),
            name: name.unwrap_or_default(),
            at: at.to_string_lossy().into_owned(),
            pick: None,
            run: None,
            checked: None,
            problem: None,
            fresh: true,
        }
    }
    /// Entsteht gerade eines?
    pub fn busy(&self) -> bool {
        self.run.is_some()
    }
    /// Sucht gerade jemand den Ordner aus?
    pub fn picking(&self) -> bool {
        self.pick.is_some()
    }
    /// Rückgabe: das fertige Projekt
    pub fn ui(&mut self, ui: &mut Ui) -> Option<PathBuf> {
        let made = self.finish(ui);
        let low = 132.0;
        let high = (ui.available_height() - low).max(150.0);
        ScrollArea::vertical().max_height(high).min_scrolled_height(high).auto_shrink([false, false]).show(ui, |ui| {
            ui.add_enabled_ui(self.run.is_none(), |ui| self.kinds(ui));
        });
        ui.add_space(10.0);
        ui.add_enabled_ui(self.run.is_none(), |ui| self.fields(ui));
        ui.add_space(8.0);
        self.foot(ui);
        made
    }
    /// Das Fenster zum Aussuchen liegt über allem und kommt deshalb zuletzt
    pub fn over(&mut self, ctx: &egui::Context) {
        if let Some(d) = folder::ui(ctx, &mut self.pick) {
            self.at = d.to_string_lossy().into_owned();
        }
    }
    fn kinds(&mut self, ui: &mut Ui) {
        let w = ui.available_width() - 8.0;
        let n = ((w / 214.0) as usize).clamp(2, 6);
        let gap = 10.0;
        ui.spacing_mut().item_spacing = vec2(gap, gap);
        let wide = (w - gap * (n - 1) as f32) / n as f32;
        for (row, all) in KINDS.chunks(n).enumerate() {
            ui.horizontal(|ui| {
                for (i, k) in all.iter().enumerate() {
                    let i = row * n + i;
                    let t = Tile { title: &k.title, about: &k.about, icon: icon(k.name), on: i == self.kind };
                    let r = cards::tile(ui, wide, &t, |ui| cards::kind_picture(ui.ctx(), k));
                    if r.clicked() {
                        self.kind = i;
                    }
                }
            });
        }
    }
    fn fields(&mut self, ui: &mut Ui) {
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.horizontal(|ui| {
            let name = label(ui, "Name");
            let r = ui.label_inputs_by(name, |ui| field(ui, &mut self.name, 260.0));
            if std::mem::take(&mut self.fresh) {
                r.request_focus();
            }
            if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                self.start();
            }
            let good = slug(&self.name);
            if !name_ok(&self.name) && name_ok(&good) && ui.button(format!("Call it {good}")).clicked() {
                self.name = good;
            }
        });
        ui.horizontal(|ui| {
            let folder = label(ui, "Folder");
            let wide = (ui.available_width() - 110.0).clamp(200.0, 560.0);
            ui.label_inputs_by(folder, |ui| field(ui, &mut self.at, wide));
            if ui.button(format!("{}  Choose …", icons::FOLDER_OPEN)).clicked() {
                self.pick = Some(Pick::open(Goal::Place, Path::new(self.at.trim())));
            }
        });
    }
    /// Unter den Feldern: was entsteht oder was nicht geht, und der Knopf
    fn foot(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if let Some(r) = &self.run {
                let part = (progress::written() - r.from) as f32 / r.all.max(1) as f32;
                let bar = ProgressBar::new(part.clamp(0.02, 1.0)).desired_width(300.0).fill(theme::ACCENT_DIM);
                ui.add(bar);
                ui.label(RichText::new(format!("Creating {} …", r.title)).color(theme::TEXT));
                ui.ctx().request_repaint_after(Duration::from_millis(40));
                return;
            }
            let good = self.target();
            let ink = if good.is_ok() { theme::ON_ACCENT } else { theme::WEAK };
            let b = Button::new(strong("Create project").size(13.5).color(ink)).min_size(vec2(150.0, 32.0));
            let b = if good.is_ok() { b.fill(theme::ACCENT) } else { b };
            if ui.add_enabled(good.is_ok(), b).clicked() {
                self.start();
            }
            let (text, ink) = match (&self.problem, &good) {
                (Some(p), _) => (p.clone(), theme::BAD),
                (_, Err(p)) => (p.clone(), theme::WARN),
                (_, Ok(p)) => (format!("{}  {}", icons::FOLDER_PLUS, p.display()), theme::WEAK),
            };
            ui.add(egui::Label::new(RichText::new(text).size(12.0).color(ink)).wrap());
        });
    }
    /// Ordner des neuen Projekts, oder warum es so nicht geht
    fn target(&mut self) -> Result<PathBuf, String> {
        let key = format!("{}\n{}", self.at, self.name);
        if let Some((k, r, t)) = &self.checked
            && *k == key
            && t.elapsed() < AGAIN
        {
            return r.clone();
        }
        if self.checked.as_ref().is_some_and(|c| c.0 != key) {
            self.problem = None;
        }
        let r = check(self.at.trim(), &self.name);
        self.checked = Some((key, r.clone(), Instant::now()));
        r
    }
    fn start(&mut self) {
        self.checked = None;
        if self.run.is_some() || self.target().is_err() {
            return;
        }
        let k = &KINDS[self.kind];
        let (at, name) = (PathBuf::from(self.at.trim()), self.name.clone());
        let work = move || -> Result<PathBuf> {
            std::fs::create_dir_all(&at).with_context(|| {
                format!("the folder {} cannot be created. Choose one you may write into", at.display())
            })?;
            let new = NewGame::at(&at, &name)?;
            new.create(k)?;
            Ok(new.dir)
        };
        self.problem = None;
        let (from, all, title) = (progress::written(), progress::steps(k), self.name.clone());
        match std::thread::Builder::new().name("new project".into()).stack_size(8 << 20).spawn(work) {
            Ok(job) => self.run = Some(Run { from, all, title, job }),
            Err(e) => self.problem = Some(format!("The project could not be created: {e}")),
        }
    }
    fn finish(&mut self, ui: &Ui) -> Option<PathBuf> {
        let r = self.run.take_if(|r| r.job.is_finished())?;
        self.checked = None;
        ui.ctx().request_repaint();
        match r.job.join() {
            Ok(Ok(dir)) => return Some(dir),
            Ok(Err(e)) => self.problem = Some(format!("The project could not be created: {e:#}")),
            Err(_) => self.problem = Some("The project could not be created, the reason is in the console".into()),
        }
        None
    }
}
/// Vor dem Anlegen: Geht das, und welcher Ordner entsteht?
fn check(at: &str, name: &str) -> Result<PathBuf, String> {
    if name.is_empty() {
        return Err("The project needs a name".into());
    }
    let at = Path::new(at);
    if !at.is_absolute() {
        return Err("The folder has to be a full path, choose one".into());
    }
    if at.is_file() {
        return Err(format!("{} is a file, not a folder", at.display()));
    }
    if !at.ancestors().any(Path::is_dir) {
        return Err(format!("There is no drive for {}", at.display()));
    }
    NewGame::at(at, name).map(|n| n.dir).map_err(|e| e.to_string())
}
fn label(ui: &mut Ui, t: &str) -> egui::Id {
    let (r, resp) = ui.allocate_exact_size(vec2(52.0, 28.0), egui::Sense::hover());
    resp.says(t);
    let font = egui::FontId::proportional(13.0);
    ui.painter().text(r.left_center(), egui::Align2::LEFT_CENTER, t, font, theme::WEAK);
    resp.id
}
fn field(ui: &mut Ui, t: &mut String, w: f32) -> Response {
    ui.add(TextEdit::singleline(t).desired_width(w).margin(Margin::symmetric(8, 6)))
}
/// Statt eines Bildes, solange es zu einer Art keines gibt
fn icon(kind: &str) -> &'static str {
    match kind {
        "cards" => icons::CARDS,
        "arena" | "firstperson" => icons::CROSSHAIR,
        "factory" => icons::FACTORY,
        "football" => icons::SOCCER_BALL,
        "metroidvania" => icons::MAP_TRIFOLD,
        "platformer" | "platformer2d" => icons::STAIRS,
        "puzzle" => icons::PUZZLE_PIECE,
        "racing" => icons::FLAG_CHECKERED,
        "rhythm" => icons::MUSIC_NOTES,
        "rpg2d" => icons::SWORD,
        "story" => icons::CHAT_CIRCLE_TEXT,
        "strategy" => icons::STRATEGY,
        "survival" => icons::CAMPFIRE,
        "tactics" => icons::CHECKERBOARD,
        "thirdperson" => icons::PERSON_SIMPLE_RUN,
        "topdown" | "topdown2d" => icons::GHOST,
        "town" => icons::BUILDINGS,
        "wildlife" => icons::RABBIT,
        _ => icons::CUBE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_project_needs_a_free_place() {
        let d = std::env::temp_dir().join(format!("skald-form-{}", std::process::id()));
        std::fs::create_dir_all(d.join("old")).unwrap();
        let at = &*d.to_string_lossy().into_owned();
        assert_eq!(check(at, "new"), Ok(d.join("new")));
        assert_eq!(check(&d.join("not/yet").to_string_lossy(), "new"), Ok(d.join("not/yet/new")));
        for (at, name, why) in [
            (at, "", "needs a name"),
            (at, "my game", "cannot be used as a name"),
            (at, "old", "already exists"),
            ("games", "new", "full path"),
        ] {
            assert!(check(at, name).unwrap_err().contains(why), "{at} {name}");
        }
        std::fs::remove_dir_all(d).ok();
    }
}
