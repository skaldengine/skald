mod errors;
mod ink;
mod place;
mod sheet;
mod shelf;
mod slang;
mod typing;
mod words;

pub use place::go;
pub(crate) use sheet::Sheet;

use crate::{
    action::Action,
    editor::{Cx, Editor},
    panel::{Home, Panel, PanelInfo},
    prompt::Prompt,
    theme::{self, icons, widgets},
    toast::Tone,
};
use egui::{Rect, Ui, UiBuilder, vec2};
use std::{collections::HashMap, time::SystemTime};

pub const PANEL: PanelInfo = PanelInfo {
    id: "scripts",
    title: "Scripts",
    icon: icons::CODE,
    help: "Read the scripts of the game and change them, errors lead to their line",
    home: Home::Centre,
    actions: ACTIONS,
    make: || Box::new(Scripts::default()),
};
const ACTIONS: &[Action] = &[Action::new("script.new", "New script …", "", |cx| {
    let hint = "In scripts/. Others use it with require(\"name\"), one in parts/ is a building block for scenes";
    cx.ed.prompt = Some(Prompt::new("New script", hint, "", create));
})
.icon(icons::FILE_CODE)
.menu("Create")];

#[derive(Default)]
pub struct Code {
    pub file: String,
    line: Option<u32>,
    since: HashMap<String, SystemTime>,
}
impl Code {
    pub fn renamed(&mut self, from: &str, to: &str) {
        if self.file == from {
            self.file = to.into();
        }
        if let Some(t) = self.since.remove(from) {
            self.since.insert(to.into(), t);
        }
    }
}
impl Editor {
    pub fn open_script(&mut self, file: &str, line: Option<u32>) -> bool {
        if !file.ends_with(".luau") || !self.docs.p.has(file) {
            return false;
        }
        if let Err(e) = self.docs.p.open(file) {
            self.toasts.add(Tone::Bad, format!("{e:#}"));
            return true;
        }
        self.code.file = file.into();
        self.code.line = line;
        self.show.push("scripts".into());
        true
    }
    pub fn warn_unsaved_scripts(&mut self) {
        let own = format!("scripts/{}.luau", self.docs.scene);
        let mut all = self.docs.p.unsaved_files();
        all.retain(|f| f.ends_with(".luau") && *f != own);
        if !all.is_empty() {
            let t = format!("Not saved yet, the game still plays the old text: {}", all.join(", "));
            self.toasts.add(Tone::Info, t);
        }
    }
}
fn create(cx: &mut Cx, name: &str) {
    if let Some(made) = cx.ed.begin_new("script", name) {
        cx.ed.open_script(&made.file, None);
    }
}

#[derive(Default)]
struct Scripts {
    shelf: shelf::Shelf,
    sheet: Sheet,
}
impl Panel for Scripts {
    fn margin(&self) -> i8 {
        0
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let all = ui.available_rect_before_wrap();
        let side = if all.width() > 560.0 { (all.width() * 0.2).clamp(170.0, 260.0) } else { 0.0 };
        let (left, right) = all.split_left_right_at_x(all.left() + side);
        self.shelf.scan(cx);
        if side > 0.0 {
            ui.painter().vline(left.right(), left.y_range(), egui::Stroke::new(1.0, theme::line()));
            part(ui, left, |ui| self.shelf.list(ui, cx));
        }
        let right = crate::debug::beside(ui, cx, right);
        part(ui, right, |ui| {
            if side == 0.0 {
                self.shelf.choose(ui, cx);
            }
            let file = cx.ed.code.file.clone();
            if file.is_empty() || !cx.ed.docs.p.has(&file) || cx.ed.docs.p.open(&file).is_err() {
                cx.ed.code.file.clear();
                let more = "Choose one, or click an error in the console";
                return widgets::empty(ui, icons::CODE, "No script is open", more);
            }
            self.sheet.ui(ui, cx, &file);
        });
    }
}
pub(crate) fn part(ui: &mut Ui, r: Rect, f: impl FnOnce(&mut Ui)) {
    ui.scope_builder(UiBuilder::new().max_rect(r.shrink2(vec2(6.0, 5.0))), f);
}
