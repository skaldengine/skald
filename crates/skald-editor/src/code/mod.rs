//! Skripte lesen und kleine Änderungen machen: links alle, rechts der Text mit Zeilennummern, Farben und Fehlern.
//! Geschrieben wird in dasselbe Projekt wie alles andere, also mit Rückgängig und Speichern.
mod errors;
mod ink;
mod place;
mod sheet;
mod shelf;
mod slang;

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
use skald_edit::Named;
use std::{collections::HashMap, time::SystemTime};

pub const PANEL: PanelInfo = PanelInfo {
    id: "scripts",
    title: "Scripts",
    icon: icons::CODE,
    help: "Read the scripts of the game and change them, errors lead to their line",
    home: Home::Bottom,
    actions: ACTIONS,
    make: || Box::new(Scripts::default()),
};
const ACTIONS: &[Action] = &[Action::new("script.new", "New script …", "", |cx| {
    let hint = "In scripts/. Others use it with require(\"name\"), one in parts/ is a building block for scenes";
    cx.ed.prompt = Some(Prompt::new("New script", hint, "", create));
})
.icon(icons::FILE_CODE)
.menu("Create")];

const MODULE: &str =
    "-- {name}\nlocal M = {}\n\nfunction M.hello()\n    print(\"hello from {name}\")\nend\n\nreturn M\n";
const PART: &str = "-- {name}: write parts.{name} = {} at a thing in a scene, and it has this\nlocal Part = { keys = { \
                    speed = 1 } }\n\nfunction Part.new(e, o)\n    return {}\nend\nfunction Part:tick(dt)\n    -- self.e \
                    is the thing, self.o are its options\nend\n\nreturn Part\n";

#[derive(Default)]
pub struct Code {
    /// `scripts/boss.luau`, leer: keines
    pub file: String,
    /// Diese Zeile soll gleich zu sehen sein, ab 1
    line: Option<u32>,
    /// Seit wann der Text einer Datei so ist. Ältere Fehler gelten nicht mehr
    since: HashMap<String, SystemTime>,
}
impl Code {
    /// Die Datei heißt jetzt anders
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
    /// Ein Skript des Spiels zeigen, auf Wunsch an dieser Zeile. `false`: Das ist keines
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
    /// Beim Spielen: Was `require` holt, liest das Spiel von der Platte. Nur das Skript der Szene bekommt es von hier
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
    let name = name.trim();
    let name = name.strip_prefix("scripts/").unwrap_or(name);
    let name = name.strip_suffix(".luau").unwrap_or(name);
    if let Err(e) = Named::Script.check(name) {
        return cx.ed.toasts.add(Tone::Bad, format!("{e:#}"));
    }
    let file = format!("scripts/{name}.luau");
    let (text, short) = match name.strip_prefix("parts/") {
        Some(n) => (PART, n),
        None => (MODULE, name),
    };
    let text = text.replace("{name}", short);
    let done = cx.ed.edit(&format!("New script {name}"), |p| {
        p.create(&file)?;
        p.set_text(&file, &text)
    });
    if done.is_some() {
        cx.ed.open_script(&file, None);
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
        // Schmal: Die Liste wird zu einer Auswahl darüber
        let side = if all.width() > 560.0 { (all.width() * 0.2).clamp(170.0, 260.0) } else { 0.0 };
        let (left, right) = all.split_left_right_at_x(all.left() + side);
        self.shelf.scan(cx);
        if side > 0.0 {
            ui.painter().vline(left.right(), left.y_range(), egui::Stroke::new(1.0, theme::LINE));
            part(ui, left, |ui| self.shelf.list(ui, cx));
        }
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
