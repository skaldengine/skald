//! Shader des Spiels: links alle, in der Mitte der Text mit den Fehlern des Übersetzers an ihrer Zeile, rechts ein Bild
//! davon und seine Werte. Geschrieben wird in dasselbe Projekt wie alles andere, also mit Rückgängig und Speichern.
mod assign;
mod create;
mod defaults;
mod list;
mod marks;
mod nodes;
mod proof;
mod role;
mod side;
mod users;

use crate::{
    code::{Sheet, part},
    editor::{Cx, Editor},
    panel::{Home, Panel, PanelInfo},
    theme::{self, icons, widgets},
    toast::Tone,
};
use egui::{Stroke, Ui};
use skald_render::Shelf;
use std::collections::HashMap;

pub const PANEL: PanelInfo = PanelInfo {
    id: "shaders",
    title: "Shaders",
    icon: icons::GRAPHICS_CARD,
    help: "Write shaders of your own, see them on a ball at once, and put them on things",
    home: Home::Bottom,
    actions: create::ACTIONS,
    make: || Box::new(Bench::default()),
};

#[derive(Default)]
pub struct Shaders {
    /// Ohne Ordner und Endung, leer: keiner
    pub name: String,
    /// Diese Zeile soll gleich zu sehen sein, ab 1
    line: Option<u32>,
    pub proof: proof::Proof,
    /// Werte zum Ausprobieren, je Shader und Fassung
    tried: HashMap<String, role::Table>,
    start: create::Start,
}
impl Editor {
    /// Einen Shader des Spiels zeigen, auf Wunsch an dieser Zeile. `false`: Das ist keiner
    pub fn open_shader(&mut self, file: &str, line: Option<u32>) -> bool {
        let name = file.strip_prefix("shaders/").and_then(|f| f.strip_suffix(".slang"));
        let Some(name) = name.filter(|n| !n.contains('/') && self.docs.p.has(file)) else { return false };
        if let Err(e) = self.docs.p.open(file) {
            self.toasts.add(Tone::Bad, format!("{e:#}"));
            return true;
        }
        (self.shaders.name, self.shaders.line) = (name.into(), line);
        self.show.push("shaders".into());
        true
    }
}
/// Was in diesem Shader nicht stimmt, nach Zeilen
fn wrong(s: &Shelf, name: &str) -> Vec<(u32, String)> {
    let mut all = marks::marks(&format!("{name}.slang"), s.faults().map(|f| f.1));
    let own = s.faults().find(|f| f.0.split(':').next() == Some(name));
    // Manche Meldung nennt keine Zeile, oder eine in einer eingebundenen Datei
    if let Some((_, why)) = own.filter(|_| all.is_empty()) {
        all.push((1, marks::first(why).into()));
    }
    all
}
/// Datei, Text, und ob er sich hier nur lesen lässt
fn source(cx: &mut Cx, s: &Shelf, name: &str) -> Option<(String, String, bool)> {
    let (own, p) = (format!("shaders/{name}.slang"), &mut cx.ed.docs.p);
    if !name.is_empty() && p.has(&own) && p.open(&own).is_ok() {
        let text = p.text(&own)?;
        return Some((own, text, false));
    }
    let (_, label, text) = s.all().find(|a| a.0 == name && a.1 != own)?;
    Some((label.into(), text.into(), true))
}

#[derive(Default)]
struct Bench {
    list: list::List,
    sheet: Sheet,
    nodes: nodes::Picture,
    /// Ein Shader aus Knoten zeigt trotzdem seinen Text
    text: bool,
    side: side::Side,
}
impl Panel for Bench {
    fn margin(&self) -> i8 {
        0
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let shelf = cx.ed.shaders.proof.shelf(&cx.ed.docs.p, cx.live.as_ref());
        self.list.scan(cx, &shelf);
        let all = ui.available_rect_before_wrap();
        // Schmal: Die Liste wird zu einer Auswahl darüber, noch schmaler liegt das Bild unter dem Text
        let left = if all.width() > 820.0 { (all.width() * 0.16).clamp(170.0, 240.0) } else { 0.0 };
        let (shelves, rest) = all.split_left_right_at_x(all.left() + left);
        let line = Stroke::new(1.0, theme::LINE);
        if left > 0.0 {
            ui.painter().vline(shelves.right(), shelves.y_range(), line);
            part(ui, shelves, |ui| self.list.ui(ui, cx));
        }
        let name = cx.ed.shaders.name.clone();
        let Some((file, text, fixed)) = source(cx, &shelf, &name) else {
            cx.ed.shaders.name.clear();
            return part(ui, rest, |ui| {
                if left == 0.0 {
                    self.list.choose(ui, cx);
                }
                let more = "Choose one, or begin a new one with +. There are templates and finished ones to take along";
                widgets::empty(ui, icons::GRAPHICS_CARD, "No shader is open", more);
            });
        };
        let (mid, side) = if rest.width() > 560.0 {
            let (mid, side) = rest.split_left_right_at_x(rest.right() - (rest.width() * 0.36).clamp(250.0, 460.0));
            ui.painter().vline(side.left(), side.y_range(), line);
            (mid, side)
        } else {
            let (mid, side) = rest.split_top_bottom_at_y(rest.top() + rest.height() * 0.5);
            ui.painter().hline(side.x_range(), side.top(), line);
            (mid, side)
        };
        let go = cx.ed.shaders.line.take();
        let drawn = !fixed && nodes::has(cx, &name);
        self.text |= go.is_some();
        part(ui, mid, |ui| {
            if left == 0.0 {
                self.list.choose(ui, cx);
            }
            if fixed {
                ui.label(theme::small("It belongs to a package, so it can only be read here").color(theme::WEAK));
            }
            let wrong = wrong(&shelf, &name);
            if drawn {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.text, false, "Nodes");
                    ui.selectable_value(&mut self.text, true, "Text").on_hover_text("What the nodes say, only to read");
                });
                if !self.text {
                    if let Some((n, t)) = wrong.first() {
                        ui.label(theme::small(format!("{}  line {n}: {t}", icons::WARNING)).color(theme::BAD));
                    }
                    return self.nodes.ui(ui, cx, &name);
                }
            }
            self.sheet.shader(ui, cx, (&file, &text), (wrong, go), fixed || drawn);
        });
        part(ui, side, |ui| self.side.ui(ui, cx, &shelf, (&name, &text, fixed)));
    }
}
