use super::{
    Shelf,
    ask::Ask,
    choice::{self, Choice},
    examples::Examples,
    folder::{self, Goal, Pick},
    make::{Made, Run},
};
use crate::{
    named::Named,
    pictures::Pictures,
    theme::{self, icons, strong},
};
use egui::{Button, Key, Margin, ProgressBar, Response, RichText, ScrollArea, TextEdit, Ui, vec2};
use skald_start::{KINDS, NewGame, name_ok, slug};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

const AGAIN: Duration = Duration::from_millis(700);

pub struct Form {
    choice: Choice,
    examples: Examples,
    pictures: Pictures,
    name: String,
    at: String,
    pick: Option<Pick>,
    run: Option<Run>,
    checked: Option<(String, Result<PathBuf, String>, Instant)>,
    problem: Option<String>,
    lacking: Option<(String, PathBuf)>,
    ask: Option<Ask>,
    fresh: bool,
}
impl Form {
    pub fn new(shelf: &Shelf) -> Self {
        let at = &shelf.projects;
        let free = |n: &String| !at.join(n).exists();
        let name = (1..100).map(|i| if i == 1 { "mygame".into() } else { format!("mygame{i}") }).find(free);
        Self {
            choice: Choice::default(),
            examples: Examples::default(),
            pictures: Pictures::default(),
            name: name.unwrap_or_default(),
            at: at.to_string_lossy().into_owned(),
            pick: None,
            run: None,
            checked: None,
            problem: None,
            lacking: None,
            ask: None,
            fresh: true,
        }
    }
    pub fn busy(&self) -> bool {
        self.run.is_some()
    }
    pub fn picking(&self) -> bool {
        self.pick.is_some()
    }
    pub fn ui(&mut self, ui: &mut Ui) -> Option<PathBuf> {
        let made = self.finish(ui);
        if self.ask.is_some() {
            self.question(ui);
            return made;
        }
        let low = 132.0;
        let high = (ui.available_height() - low).max(150.0);
        ScrollArea::vertical().max_height(high).min_scrolled_height(high).auto_shrink([false, false]).show(ui, |ui| {
            ui.add_enabled_ui(self.run.is_none(), |ui| {
                choice::ui(ui, &mut self.choice, &mut self.examples, &mut self.pictures);
            });
        });
        ui.add_space(10.0);
        ui.add_enabled_ui(self.run.is_none(), |ui| self.fields(ui));
        ui.add_space(8.0);
        self.foot(ui);
        made
    }
    pub fn over(&mut self, ctx: &egui::Context) {
        if let Some(d) = folder::ui(ctx, &mut self.pick) {
            self.at = d.to_string_lossy().into_owned();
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
    fn foot(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if let Some(r) = &self.run {
                let said = r.said();
                if said.is_empty() {
                    ui.add(ProgressBar::new(r.part()).desired_width(300.0).fill(theme::accent_dim()));
                    ui.label(RichText::new(format!("Creating {} …", r.title)).color(theme::text()));
                } else {
                    ui.spinner();
                    ui.label(RichText::new(said).color(theme::text()));
                }
                ui.ctx().request_repaint_after(Duration::from_millis(40));
                return;
            }
            let good = self.target();
            let key = self.key();
            let lacking = self.lacking.as_ref().filter(|l| l.0 == key).map(|l| l.1.clone());
            let ready = good.is_ok() || lacking.is_some();
            let ink = if ready { theme::on_accent() } else { theme::weak() };
            let title = if lacking.is_some() { "Load again" } else { "Create project" };
            let b = Button::new(strong(title).size(13.5).color(ink)).min_size(vec2(150.0, 32.0));
            let b = if ready { b.fill(theme::accent()) } else { b };
            if ui.add_enabled(ready, b).clicked() {
                match lacking {
                    Some(dir) => self.begin(Run::load(dir, self.name.clone(), false)),
                    None => self.start(),
                }
            }
            let (text, ink) = match (&self.problem, &good) {
                (Some(p), _) => (p.clone(), theme::bad()),
                (_, Err(p)) => (p.clone(), theme::warn()),
                (_, Ok(p)) => (format!("{}  {}", icons::FOLDER_PLUS, p.display()), theme::weak()),
            };
            ui.add(egui::Label::new(RichText::new(text).size(12.0).color(ink)).wrap());
        });
    }
    fn question(&mut self, ui: &mut Ui) {
        let Some(ask) = self.ask.take() else { return };
        match ask.ui(ui) {
            Some(true) => self.begin(Run::load(ask.dir, ask.name, true)),
            Some(false) => (self.problem, self.lacking) = (Some(ask.refused()), Some((self.key(), ask.dir))),
            None => self.ask = Some(ask),
        }
    }
    fn key(&self) -> String {
        format!("{}\n{}", self.at, self.name)
    }
    fn target(&mut self) -> Result<PathBuf, String> {
        let key = self.key();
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
        let (at, name) = (PathBuf::from(self.at.trim()), self.name.clone());
        self.begin(match &self.choice {
            Choice::Kind(i) => Run::create(at, name, &KINDS[*i]),
            Choice::Example(e) => Run::example(at, name, e.name.clone()),
        });
    }
    fn begin(&mut self, run: std::io::Result<Run>) {
        (self.problem, self.lacking) = (None, None);
        match run {
            Ok(run) => self.run = Some(run),
            Err(e) => self.problem = Some(format!("The project could not be created: {e}")),
        }
    }
    fn finish(&mut self, ui: &Ui) -> Option<PathBuf> {
        let run = self.run.take_if(|r| r.is_finished())?;
        self.checked = None;
        ui.ctx().request_repaint();
        match run.end() {
            Ok(Made { dir, lacks: None, asks }) if asks.is_empty() => return Some(dir),
            Ok(Made { dir, lacks: None, asks }) => self.ask = Some(Ask { dir, name: self.name.clone(), all: asks }),
            Ok(Made { dir, lacks, .. }) => (self.lacking, self.problem) = (Some((self.key(), dir)), lacks),
            Err(why) => self.problem = Some(why),
        }
        None
    }
}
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
    ui.painter().text(r.left_center(), egui::Align2::LEFT_CENTER, t, font, theme::weak());
    resp.id
}
fn field(ui: &mut Ui, t: &mut String, w: f32) -> Response {
    ui.add(TextEdit::singleline(t).desired_width(w).margin(Margin::symmetric(8, 6)))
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
