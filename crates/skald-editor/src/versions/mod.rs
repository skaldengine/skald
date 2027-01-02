mod rows;
mod work;

pub use work::{Versions, step};

use crate::{
    buttons::Button,
    editor::Cx,
    panel::{Home, Panel, PanelInfo},
    projects::settings::{head, note},
    question::Question,
    start::main_button,
    theme::{self, icons, widgets},
};
use egui::{Event, Label, RichText, ScrollArea, Ui};
use serde_json::json;
use skald_edit::git::Version;
use std::mem::take;
use work::{FIRST, Seen};

pub const PANELS: &[&PanelInfo] = &[&PANEL];
pub const BUTTONS: &[Button] = &[];

const PANEL: PanelInfo = PanelInfo {
    id: "versions",
    title: "Versions",
    icon: icons::GIT_COMMIT,
    help: "Keep the game as it is now, see what changed, and go back to an earlier version",
    home: Home::Hidden,
    actions: &[],
    make: || Box::new(Window::default()),
};
const HOME: &str = "https://git-scm.com";

#[derive(Default)]
struct Window {
    frame: Option<u64>,
}
impl Panel for Window {
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let frame = ui.ctx().cumulative_frame_nr();
        let returned = ui.input(|i| i.events.contains(&Event::WindowFocused(true)));
        if returned || self.frame.is_none_or(|last| frame > last + 2) {
            cx.ed.projects.versions.again();
        }
        self.frame = Some(frame);
        let mut versions = take(&mut cx.ed.projects.versions);
        versions.shown = true;
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| versions.ui(ui, cx));
        versions.load(ui.ctx(), cx.ed.docs.p.game().to_path_buf());
        cx.ed.projects.versions = versions;
    }
}

impl Versions {
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        match self.take_seen() {
            None => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Looking at the files …");
                });
            }
            Some(Err(e)) => {
                ui.add(Label::new(RichText::new(&e).color(theme::bad())).wrap());
                if ui.button("Look again").clicked() {
                    self.again();
                }
                self.seen = Some(Err(e));
            }
            Some(Ok(seen)) => {
                self.page(ui, cx, &seen);
                self.seen = Some(Ok(seen));
            }
        }
    }
    fn page(&mut self, ui: &mut Ui, cx: &mut Cx, seen: &Seen) {
        if !seen.state.installed {
            head(ui, "Git is not installed");
            note(ui, theme::weak(), "Versions are kept by Git, a free program. Install it, then start Skald again.");
            if ui.button(format!("{}  Get Git", icons::DOWNLOAD_SIMPLE)).on_hover_text(HOME).clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(HOME));
            }
            return;
        }
        if !seen.state.started {
            return self.begin_page(ui, seen);
        }
        if seen.state.by.is_none() {
            note(ui, theme::weak(), "Every version says who made it, and Git does not know your name yet.");
            self.name_line(ui);
            let named = !self.name.trim().is_empty() && !self.waits();
            if ui.add_enabled(named, egui::Button::new("Use this name")).clicked() {
                self.wish("git.name", json!({"name": self.name}));
            }
        } else if let Some(why) = &seen.state.hindered {
            ui.add(Label::new(RichText::new(format!("{}  {why}", icons::WARNING)).color(theme::warn())).wrap());
        }
        self.changed(ui, seen);
        self.history(ui, cx, seen);
    }
    fn name_line(&mut self, ui: &mut Ui) {
        widgets::line(ui, "Your name", &mut self.name, "Everybody who gets the project can read it");
    }
    fn begin_page(&mut self, ui: &mut Ui, seen: &Seen) {
        head(ui, "This game keeps no versions yet");
        note(
            ui,
            theme::weak(),
            "A version is the whole game at one moment. You can look at every version later and go back to it, and \
             nothing is ever lost on the way. Versions stay on this computer.",
        );
        ui.add_space(6.0);
        if seen.state.by.is_none() {
            self.name_line(ui);
            ui.add_space(4.0);
        }
        let ready = !self.waits() && (seen.state.by.is_some() || !self.name.trim().is_empty());
        let first = ui.add_enabled_ui(ready, |ui| main_button(ui, icons::GIT_COMMIT, "Keep the first version", true));
        if first.inner.clicked() {
            let args = if seen.state.by.is_some() { json!({}) } else { json!({"name": self.name}) };
            self.wish("git.start", args);
        }
        self.working(ui);
    }
    fn working(&self, ui: &mut Ui) {
        if self.waits() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("One moment …");
            });
        }
    }
    fn changed(&mut self, ui: &mut Ui, seen: &Seen) {
        head(ui, "Since the last version");
        if seen.files.is_empty() {
            note(ui, theme::weak(), "Nothing has changed");
            return self.working(ui);
        }
        let count = seen.files.len();
        note(
            ui,
            theme::weak(),
            &if count == 1 { String::from("1 file changed") } else { format!("{count} files changed") },
        );
        rows::files(ui, self, None, &seen.files);
        ui.add_space(4.0);
        let enter = widgets::line(ui, "What did you change?", &mut self.text, "The lamps are warmer");
        ui.add_space(2.0);
        let ready = seen.state.hindered.is_none() && !self.waits() && !self.text.trim().is_empty();
        let keep = ui.add_enabled_ui(ready, |ui| main_button(ui, icons::GIT_COMMIT, "Keep this version", true)).inner;
        if keep.clicked() || enter && ready {
            self.wish("git.keep", json!({"text": self.text}));
        }
        self.working(ui);
    }
    fn history(&mut self, ui: &mut Ui, cx: &mut Cx, seen: &Seen) {
        head(ui, "All versions");
        if seen.versions.is_empty() {
            return note(ui, theme::weak(), "There is none yet");
        }
        let older = seen.versions.len() == self.most + FIRST;
        note(
            ui,
            theme::weak(),
            &match seen.versions.len() {
                1 => String::from("1 version"),
                n if older => format!("The newest {n} versions"),
                n => format!("{n} versions"),
            },
        );
        for (i, version) in seen.versions.iter().enumerate() {
            let open = self.open.version.as_ref() == Some(&version.version);
            if rows::version(ui, version, open) {
                self.toggle_version(&version.version);
            }
            if open {
                self.one(ui, cx, version, i > 0 || !seen.files.is_empty());
            }
        }
        if older && ui.button("Older versions").clicked() {
            self.most += 100;
            self.again();
        }
    }
    fn one(&mut self, ui: &mut Ui, cx: &mut Cx, version: &Version, differs: bool) {
        ui.indent(&version.version, |ui| {
            if differs && ui.add_enabled(!self.waits(), egui::Button::new("Go back to this version")).clicked() {
                self.asked = Some(json!({"version": version.version}));
                ask(cx, version);
            }
            match self.within.take() {
                Some(Ok(files)) => {
                    rows::files(ui, self, Some(version), &files);
                    self.within = Some(Ok(files));
                }
                Some(Err(e)) => {
                    note(ui, theme::weak(), &e);
                    self.within = Some(Err(e));
                }
                None => {}
            }
        });
    }
}
fn ask(cx: &mut Cx, version: &Version) {
    cx.ed.question = Some(Question {
        title: format!("Go back to \"{}\"?", version.text),
        text: "All files of the game become as they were then. What is not kept yet is kept as a version first, and \
               every version stays in the list, so you can return at any time."
            .into(),
        answers: vec![
            ("Go back", |cx| {
                if let Some(args) = cx.ed.projects.versions.asked.take() {
                    cx.ed.projects.versions.wish("git.back", args);
                }
            }),
            ("Cancel", |cx| cx.ed.projects.versions.asked = None),
        ],
    });
}
