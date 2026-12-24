//! Bögen und Figuren in Bewegung: die Bühne, darunter die Bilder oder die Zeitachse, daneben alle Felder. Abgespielt
//! wird mit den Bausteinen des Spiels, aber ohne es: Hier läuft alles, auch wenn keine Szene die Figur benutzt.
mod bar;
mod bones;
mod cells;
mod details;
mod film;
mod head;
mod keys;
mod lane;
mod list;
mod read;
mod run;
mod stage;
mod strip;

use super::table::View;
use crate::{
    action::Action,
    data,
    editor::Cx,
    graph::sheet::file_name,
    inspector::schema::Field,
    panel::{Home, Panel, PanelInfo},
    prompt::Prompt,
    theme::{self, icons, widgets},
};
use egui::{Rect, RichText, Stroke, Ui, UiBuilder, vec2};
use read::{Doc, Sort};
use skald_core::flat::Drawn;
use skald_edit::{ThingId, json};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

pub const PANEL: PanelInfo = PanelInfo {
    id: "sprites",
    title: "Sprites",
    icon: icons::PERSON_ARMS_SPREAD,
    help: "Pictures and figures of a 2D game in motion: clips picture by picture, bones and motions on a time line",
    home: Home::Hidden,
    actions: ACTIONS,
    make: || Box::new(Panels),
};
const ACTIONS: &[Action] = &[Action::new("sprites.new", "New sprite …", "", |cx| {
    let hint = "Its picture has the same name and lies beside it: sprites/<name>.png, or .aseprite";
    cx.ed.prompt = Some(Prompt::new("New sprite", hint, "", create));
})
.icon(icons::PERSON_ARMS_SPREAD)
.menu("Create")];
/// So lange zählt es, wenn das Spiel ein Bild nicht lesen konnte. Jeder Versuch liest es ganz
const AGAIN: Duration = Duration::from_secs(1);

#[derive(Default)]
pub struct Figs {
    /// `cave/hero` für `sprites/cave/hero.toml`
    file: String,
    /// Bewegung auf der Bühne, leer: die, mit der die Figur anfängt
    clip: String,
    /// Stück, dessen Felder daneben stehen
    pick: Option<(Sort, String)>,
    /// Gewähltes Bild der Bewegung
    frame: Option<usize>,
    /// Bild des Bogens, das ohne Bewegung zu sehen ist
    cell: Option<u32>,
    view: View,
    run: run::Run,
    /// Das vorige Bild scheint durch
    ghost: bool,
    /// Ohne Knochen
    bare: bool,
    find: String,
    /// Was der offene Name werden soll
    asked: Sort,
    read: Option<(u64, Result<Arc<Doc>, String>)>,
    fields: Option<(u64, ThingId, String, Arc<Vec<Field>>)>,
    failed: Option<(u64, Instant, String)>,
}
impl Figs {
    fn path(&self) -> String {
        format!("sprites/{}.toml", self.file)
    }
    fn open(&mut self, file: &str) {
        if self.file != file {
            *self = Self { file: file.into(), ghost: self.ghost, bare: self.bare, ..Default::default() };
        }
    }
}
impl crate::Editor {
    /// `sprites/hero.toml` hier zeigen, mit dieser Bewegung, diesem Knochen oder Teil. `false`: gehört nicht hierher
    pub fn open_figure(&mut self, file: &str, group: &str, name: &str) -> bool {
        let Some(n) = file.strip_prefix("sprites/").and_then(|f| f.strip_suffix(".toml")) else { return false };
        let figs = &mut self.flat.figs;
        figs.open(n);
        if let Some(sort) = Sort::ALL.into_iter().find(|s| s.key() == group) {
            figs.pick = Some((sort, name.into()));
            if sort.moves() {
                figs.clip = name.into();
            }
        }
        self.show.push(PANEL.id.into());
        true
    }
}
fn create(cx: &mut Cx, name: &str) {
    if let Some(name) = file_name(name) {
        begin(cx, &name);
    }
}
fn begin(cx: &mut Cx, name: &str) {
    let file = format!("sprites/{name}.toml");
    if cx.ed.edit(&format!("New sprite {name}"), |p| p.create(&file)).is_some() {
        cx.ed.open_figure(&file, "", "");
    }
}
fn create_piece(cx: &mut Cx, name: &str) {
    let Some(name) = file_name(name) else { return };
    let (file, sort, cell) = (cx.ed.flat.figs.path(), cx.ed.flat.figs.asked, cx.ed.flat.figs.cell);
    let begin = data::new_piece(&cx.ed.docs.p, &file, &format!("{}.*", sort.key()));
    let v = match cell.filter(|_| sort == Sort::Clip) {
        Some(c) => json!({ "frames": c.to_string() }),
        None => begin.unwrap_or_else(|| json!({})),
    };
    let key = format!("{}.{}", sort.key(), data::quoted(&name));
    if cx.ed.edit(&format!("New {key}"), |p| data::put(p, &file, &key, false, v)).is_some() {
        stage::choose(cx, sort, &name);
    }
}
struct Panels;
impl Panel for Panels {
    fn margin(&self) -> i8 {
        0
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let file = cx.ed.flat.figs.path();
        if cx.ed.flat.figs.file.is_empty() || cx.ed.docs.p.open(&file).is_err() {
            cx.ed.flat.figs.file.clear();
            head::ui(ui, cx, None);
            let more = "Choose one above, or make a new one";
            return widgets::empty(ui, icons::PERSON_ARMS_SPREAD, "No sprite is open", more);
        }
        let doc = doc(cx);
        head::ui(ui, cx, doc.as_deref().ok());
        let doc = match doc {
            Ok(d) => d,
            Err(e) => return widgets::empty(ui, icons::WARNING, "This sprite cannot be read", &e),
        };
        // Lässt es sich gerade nicht lesen, bleibt der letzte Stand auf der Bühne
        let (d, bad) = match drawn(cx) {
            Ok(d) => (Some(d), None),
            Err(e) => (cx.ed.flat.figs.run.last().cloned(), Some(e)),
        };
        let area = ui.available_rect_before_wrap();
        let (left, rest) = area.split_left_right_at_x(area.left() + 162.0);
        let (mid, right) = rest.split_left_right_at_x(rest.right() - (rest.width() * 0.32).clamp(240.0, 400.0));
        let line = Stroke::new(1.0, theme::LINE);
        ui.painter().vline(left.right(), area.y_range(), line);
        ui.painter().vline(right.left(), area.y_range(), line);
        part(ui, right.shrink2(vec2(8.0, 6.0)), |ui| {
            if let Some(e) = &bad {
                ui.label(RichText::new(e).size(11.5).color(theme::WARN));
                ui.add_space(4.0);
            }
            details::ui(ui, cx, &doc);
        });
        let Some(d) = d else {
            return part(ui, mid, |ui| {
                let more = bad.unwrap_or_default();
                widgets::empty(ui, icons::IMAGE, "There is nothing to show yet", &more);
            });
        };
        part(ui, left, |ui| list::ui(ui, cx, &doc, &d.sheet));
        middle(ui, cx, &doc, &d, mid);
    }
}
fn part(ui: &mut Ui, r: Rect, f: impl FnOnce(&mut Ui)) {
    ui.scope_builder(UiBuilder::new().max_rect(r), f);
}
/// Bühne, Knöpfe und darunter bei gemalten die Bilder und der Bogen, bei Figuren die Zeitachse
fn middle(ui: &mut Ui, cx: &mut Cx, doc: &Doc, d: &Arc<Drawn>, r: Rect) {
    let art = cx.ed.flat.arts.sheet(ui.ctx(), d);
    let dt = ui.input(|i| i.stable_dt).min(0.1);
    let figs = &mut cx.ed.flat.figs;
    let clip = figs.clip.clone();
    figs.run.step(d, &clip, dt);
    // Ein einzelnes Bild ohne Ereignis steht still
    let still = figs.run.play.is_still(&d.sheet.clips) && d.sheet.puppet.is_none() && figs.run.said.is_empty();
    if figs.run.on && !still || !figs.run.said.is_empty() {
        ui.ctx().request_repaint();
    }
    let motion = doc.find(Sort::Motion, &clip);
    let low = match (&d.sheet.puppet, motion) {
        (Some(_), Some(_)) => (lane::height(doc, &clip) + 4.0).min(r.height() * 0.45),
        (Some(_), None) => 0.0,
        _ => (strip::HEIGHT + 150.0).min(r.height() * 0.6),
    };
    let (top, bottom) = r.split_top_bottom_at_y(r.bottom() - low);
    let (top, buttons) = top.split_top_bottom_at_y(top.bottom() - bar::HEIGHT);
    part(ui, top, |ui| stage::ui(ui, cx, doc, d, &art));
    part(ui, buttons, |ui| bar::ui(ui, cx, doc, &d.sheet));
    if d.sheet.puppet.is_some() {
        let Some(q) = motion else { return };
        return part(ui, bottom, |ui| {
            egui::ScrollArea::vertical().auto_shrink(false).id_salt("lane").show(ui, |ui| lane::ui(ui, cx, doc, d, q));
        });
    }
    let (film, sheet) = bottom.split_top_bottom_at_y(bottom.top() + strip::HEIGHT);
    part(ui, film.shrink2(vec2(6.0, 0.0)), |ui| strip::ui(ui, cx, doc, &d.sheet, &art));
    part(ui, sheet.shrink2(vec2(6.0, 0.0)), |ui| cells::ui(ui, cx, doc, &d.sheet, &art));
}
/// Der Text, neu gelesen nach jeder Änderung
fn doc(cx: &mut Cx) -> Result<Arc<Doc>, String> {
    let (at, p) = (cx.ed.docs.p.revision(), &cx.ed.docs.p);
    let f = &mut cx.ed.flat.figs;
    if f.read.as_ref().is_none_or(|r| r.0 != at) {
        f.read = Some((at, read::read(p, &f.file).map(Arc::new).map_err(|e| format!("{e:#}"))));
    }
    f.read.as_ref().unwrap().1.clone()
}
/// Der Bogen, wie ihn das Spiel zeichnet
fn drawn(cx: &mut Cx) -> Result<Arc<Drawn>, String> {
    let (at, f) = (cx.ed.docs.p.revision(), &mut cx.ed.flat.figs);
    let Some(l) = &cx.live else { return Err("The game is still loading".into()) };
    if let Some(f) = f.failed.as_ref().filter(|f| f.0 == at && f.1.elapsed() < AGAIN) {
        return Err(f.2.clone());
    }
    let done = l.a.shelf.get(&f.file).map_err(|e| format!("{e:#}"));
    f.failed = done.as_ref().err().map(|e| (at, Instant::now(), e.clone()));
    done
}
