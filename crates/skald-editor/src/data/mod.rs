//! Alle Textdateien des Spiels, die keine Szenen sind: links die Dateien, in der Mitte ihre Tabellen, rechts Felder.
//! Was ein Schlüssel bedeutet, kommt aus der Anleitung oder aus dem Kommentar daneben, siehe `words` und `fields`.
mod canvas;
mod cells;
mod edit;
mod fields;
mod figure;
mod kinds;
mod list;
mod said;
mod shelf;
mod tiles;
pub(crate) mod words;
mod world;

use crate::named::Named;
use crate::{
    action::Action,
    editor::Cx,
    inspector::{form, schema::Field},
    panel::{Home, Panel, PanelInfo},
    prompt::Prompt,
    theme::{self, icons, widgets},
};
use egui::{Align, Layout, Rect, RichText, ScrollArea, TextEdit, Ui, UiBuilder, vec2};
use list::Entry;
use skald_edit::{Info, ThingId};
use std::{sync::Arc, time::Instant};

pub const PANELS: &[&PanelInfo] = &[&PANEL];
pub const PANEL: PanelInfo = PanelInfo {
    id: "data",
    title: "Files",
    icon: icons::FILE_TEXT,
    help: "Every text file of the game as fields: characters, items, moods, settings, and numbers of your own",
    home: Home::Bottom,
    actions: ACTIONS,
    make: || Box::new(Files),
};
const ACTIONS: &[Action] = &[Action::new("data.new", "New text file …", "", |cx| {
    let hint = "Folder and name: characters/wolf, items, numbers/waves. Scripts read it with data(\"numbers/waves\")";
    cx.ed.prompt = Some(Prompt::new("New text file", hint, "", edit::create));
})
.icon(icons::FILE_PLUS)
.menu("Create")];

/// Felder der gewählten Tabelle, neu nach jeder Änderung
struct Shown {
    entry: (ThingId, String),
    at: u64,
    /// Kommentar über der Tabelle
    said: String,
    all: Vec<Field>,
}
#[derive(Default)]
pub struct Data {
    /// `characters/wolf.toml`, leer: keine
    pub file: String,
    /// Gewählte Tabelle der Datei, siehe [`list::Entry`]
    pub pick: Option<(ThingId, String)>,
    find: String,
    /// Suche in den Tabellen
    seek: String,
    files: Option<(Instant, Vec<String>)>,
    fields: Option<Arc<Shown>>,
    /// Tabelle, deren Name gerade erfragt wird: `[bus.*]`
    asked: &'static str,
}
impl crate::Editor {
    /// Eine Textdatei als Felder zeigen. `false`: keine Tabellen darin, oder eine Szene
    pub fn open_data(&mut self, file: &str) -> bool {
        let scene = file.starts_with("scenes/") || file.starts_with("prefabs/");
        if scene || !file.ends_with(".toml") {
            return false;
        }
        if let Err(e) = self.docs.p.open(file) {
            self.toasts.add(crate::toast::Tone::Bad, format!("{e:#}"));
            return true;
        }
        if self.data.file != file {
            let d = &mut self.data;
            (d.file, d.pick, d.fields) = (file.into(), None, None);
            d.seek.clear();
        }
        self.show.push("data".into());
        true
    }
}

/// Felder einer Tabelle, deren Typ der Inspektor nicht kennt, aus der Anleitung. Leer: Auch die kennt sie nicht
pub fn manual(p: &skald_edit::Project, i: &Info) -> Vec<Field> {
    let known = kinds::of(&i.file).part(&i.key).is_some_and(|p| !words::table(p.at).is_empty());
    if known { fields::fields(p, i, "") } else { vec![] }
}
/// Felder der Tabelle `at` im Stück `i`, für Bereiche, die sie neben einem Bild zeigen: `rock` in `[tile.rock]`
pub fn below(p: &skald_edit::Project, i: &Info, at: &str) -> Vec<Field> {
    fields::fields(p, i, at)
}
pub use edit::put;
pub use figure::begin as new_piece;
pub use list::quoted;
pub(crate) use shelf::row;
pub use tiles::begin as new_tile;

pub use fields::strip;
pub use tiles::all as tile_sets;

struct Files;
impl Panel for Files {
    fn margin(&self) -> i8 {
        0
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let all = ui.available_rect_before_wrap();
        // Schmal: Die Liste der Dateien wird zu einer Auswahl
        let side = if all.width() > 720.0 { (all.width() * 0.2).clamp(190.0, 280.0) } else { 0.0 };
        let (left, rest) = all.split_left_right_at_x(all.left() + side);
        shelf::scan(cx);
        if side > 0.0 {
            line(ui, left);
            part(ui, left, |ui| shelf::files(ui, cx));
        }
        ui.scope_builder(UiBuilder::new().max_rect(rest), |ui| {
            if side == 0.0 {
                shelf::choose(ui, cx);
            }
            open(ui, cx);
        });
    }
}
fn line(ui: &Ui, r: Rect) {
    ui.painter().vline(r.right(), r.y_range(), egui::Stroke::new(1.0, theme::LINE));
}
fn part<T>(ui: &mut Ui, r: Rect, f: impl FnOnce(&mut Ui) -> T) -> T {
    ui.scope_builder(UiBuilder::new().max_rect(r.shrink2(vec2(6.0, 5.0))), f).inner
}
fn open(ui: &mut Ui, cx: &mut Cx) {
    let file = cx.ed.data.file.clone();
    if file.is_empty() || cx.ed.docs.p.open(&file).is_err() {
        cx.ed.data.file.clear();
        return widgets::empty(ui, icons::FILE_TEXT, "No file is open", "Choose one on the left, or make a new one");
    }
    let kind = kinds::of(&file);
    let infos = cx.ed.docs.p.list(&file);
    let all = list::entries(&cx.ed.docs.p, kind, &infos);
    // Verschwindet die gewählte Tabelle, zählt die erste
    let own = cx.ed.data.pick.as_ref().and_then(|p| all.iter().find(|e| e.id == p.0 && e.at == p.1));
    let now = own.or(all.first());
    let area = ui.available_rect_before_wrap();
    let few = all.len() < 2 && kind.parts.len() < 2;
    let share = if few { 0.0 } else { (area.width() * 0.3).clamp(150.0, 270.0) };
    let (tables, right) = area.split_left_right_at_x(area.left() + share);
    if !few {
        line(ui, tables);
        part(ui, tables, |ui| shelf::tables(ui, cx, kind, &all));
    }
    let Some((e, i)) = now.and_then(|e| Some((e, infos.iter().find(|i| i.id == e.id)?))) else {
        return part(ui, right, |ui| {
            widgets::empty(ui, icons::FILE_TEXT, "This file is empty", "The plus on the left adds what may stand in it")
        });
    };
    // Eben erst angelegt oder gewählt: Beim nächsten Bild steht es in der Liste
    if cx.ed.data.pick.as_ref().is_none_or(|p| !infos.iter().any(|i| i.id == p.0)) {
        cx.ed.data.pick = Some((e.id, e.at.clone()));
    }
    part(ui, right, |ui| values(ui, cx, &all, e, i));
}
/// Rechts: die Felder einer Tabelle, darunter ihr Text
fn values(ui: &mut Ui, cx: &mut Cx, all: &[Entry], e: &Entry, i: &Info) {
    head(ui, cx, all, e, i);
    let r = cx.ed.docs.p.revision();
    let now = (e.id, e.at.clone());
    if cx.ed.data.fields.as_ref().is_none_or(|f| f.entry != now || f.at != r) {
        let mut said = said::comments(&cx.ed.docs.p.source(e.id).unwrap_or_default());
        let said = said.remove(&e.at).unwrap_or_default();
        let all = fields::fields(&cx.ed.docs.p, i, &e.at);
        cx.ed.data.fields = Some(Arc::new(Shown { entry: now, at: r, said, all }));
    }
    let f = cx.ed.data.fields.clone().unwrap();
    ScrollArea::vertical().auto_shrink(false).id_salt(("values", e.id, &e.at)).show(ui, |ui| {
        ui.push_id((e.id, &e.at), |ui| {
            if !f.said.is_empty() {
                ui.label(RichText::new(&f.said).size(12.0).color(theme::WEAK));
                ui.add_space(3.0);
            }
            if f.all.is_empty() {
                ui.weak("Nothing in here yet");
            }
            figure::preview(ui, cx, e, &i.file);
            form::show(ui, cx, &[e.id.into()], &f.all, "");
            ui.add_space(3.0);
            edit::lists(ui, cx, e);
            if ui.button(format!("{}  Add a value …", icons::PLUS)).clicked() {
                let hint = "speed = 4.5, name = \"Wolf\", or eyes.range = 12 inside another table";
                cx.ed.prompt = Some(Prompt::new("Add a value", hint, "", edit::value));
            }
            ui.add_space(6.0);
            if widgets::section(ui, "As text", icons::CODE, false, |_| {}) {
                text(ui, cx, i);
            }
        });
    });
}
fn head(ui: &mut Ui, cx: &mut Cx, all: &[Entry], e: &Entry, i: &Info) {
    let kind = kinds::of(&i.file);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 1.0;
        let shown = if i.key.is_empty() { &i.file } else { &e.title };
        let room = ui.available_width() - 190.0;
        let t = widgets::cut(ui, shown, 13.5, theme::BRIGHT, room.max(60.0));
        let (r, resp) = ui.allocate_exact_size(vec2(t.size().x + 8.0, 26.0), egui::Sense::hover());
        resp.says(shown);
        ui.painter().galley(r.left_center() + vec2(2.0, -t.size().y / 2.0), t, theme::BRIGHT);
        resp.on_hover_text(format!("{}, line {}", i.file, i.line));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::mini(ui, icons::QUESTION, "What the manual says about this file").clicked() {
                cx.ed.explain(kind.page);
            }
            if widgets::mini(ui, icons::ARROW_SQUARE_OUT, "Open the file in the text editor").clicked() {
                cx.ed.open_file(&format!("{}:{}", i.file, i.line));
            }
            edit::tools(ui, cx, all, e, i);
        });
    });
    if let Some(own) = kind.own
        && let Some(p) = crate::panel::find(own)
    {
        let t = RichText::new(format!("{}  Open in {}", p.icon, p.title)).size(12.0);
        if ui.button(t).on_hover_text(p.help).clicked() {
            edit::elsewhere(cx, own, &i.file, e);
        }
    }
    ui.add_space(3.0);
}
/// Der Text dieser Tabelle. Er gilt, sobald man das Feld verlässt
fn text(ui: &mut Ui, cx: &mut Cx, i: &Info) {
    let now = cx.ed.docs.p.source(i.id).unwrap_or_default();
    let id = ui.scope_id().with(("source", i.id));
    let mut t: String = ui.data(|d| d.get_temp(id)).unwrap_or_else(|| now.clone());
    let r = ui.add(TextEdit::multiline(&mut t).code_editor().desired_width(f32::INFINITY).desired_rows(4));
    if r.has_focus() {
        ui.data_mut(|d| d.insert_temp(id, t));
        return;
    }
    ui.data_mut(|d| d.remove::<String>(id));
    if r.lost_focus() && t != now && !ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        cx.ed.edit(&format!("Edit {}", i.file), |p| p.set_source(i.id, &t));
    }
}
