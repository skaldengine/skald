//! Eigenschaften der Auswahl. Die Felder kommen aus den Typen der Engine, neue Schlüssel erscheinen von selbst.
mod curve;
mod fits;
pub mod form;
pub mod help;
pub mod hints;
mod list;
pub mod names;
pub mod parts;
pub mod pick;
mod points;
pub mod ramp;
pub mod schema;
mod shade;
pub mod slide;
pub mod text;
mod thing;
pub mod value;

use crate::{
    docs::Docs,
    editor::Cx,
    panel::{Home, Panel, PanelInfo},
    theme::{self, icons, widgets},
};
use egui::{Label, RichText, ScrollArea, Sense, Ui};
use skald_edit::{Info, Item, Kind, ThingKind};

pub const PANEL: PanelInfo = PanelInfo {
    id: "inspector",
    title: "Inspector",
    icon: icons::SLIDERS_HORIZONTAL,
    help: "Everything about the selection, for one thing or many at once",
    home: Home::Right,
    actions: &[],
    make: || Box::new(Inspector::default()),
};
#[derive(Default)]
struct Inspector {
    filter: String,
}
impl Panel for Inspector {
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if let Some(t) = cx.ed.sought("inspector") {
            self.filter = t;
        }
        let items = cx.ed.select.items().to_vec();
        let Some((last, info)) = items.last().and_then(|i| Some((*i, cx.ed.docs.p.info(i.thing)?))) else {
            widgets::empty(
                ui,
                icons::CURSOR_CLICK,
                "Nothing selected",
                "Click something in the picture or in the outline",
            );
            return;
        };
        // Nur was dieselbe Art hat wie das zuletzt gewählte, lässt sich gemeinsam ändern
        let alike = |i: &Item| cx.ed.docs.p.info(i.thing).is_some_and(|x| (x.kind, &x.key) == (info.kind, &info.key));
        let group: Vec<Item> = items.iter().copied().filter(alike).collect();
        head(ui, cx, last, &info, group.len(), items.len());
        ui.add_space(4.0);
        widgets::search(ui, &mut self.filter, "Filter the fields");
        ui.add_space(4.0);
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let one = group.len() == 1 && info.kind == Kind::Thing(ThingKind::Prefab);
            if one && parts::ui(ui, cx, last.thing, &self.filter) {
                return;
            }
            let fields = schema::fields(info.kind, &info.key);
            if fields.is_empty() {
                source(ui, cx, last);
            } else {
                form::show(ui, cx, &group, fields, &self.filter);
            }
        });
    }
}
fn head(ui: &mut Ui, cx: &mut Cx, i: Item, info: &Info, alike: usize, all: usize) {
    let kind = kind_name(info);
    ui.horizontal(|ui| {
        ui.label(theme::icon(icons::of_kind(&info.key)).size(20.0).color(theme::ACCENT));
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let name = if alike > 1 { format!("{alike} of {kind}") } else { cx.ed.docs.name(i) };
            ui.add(Label::new(theme::strong(name).size(14.0).color(theme::BRIGHT)).truncate());
            let mut line = if alike > 1 { format!("last: {}", cx.ed.docs.name(i)) } else { kind.to_string() };
            if all > alike {
                line += &format!(", {} of other kinds are left alone", all - alike);
            }
            ui.label(RichText::new(line).size(11.0).color(theme::WEAK));
        });
    });
    let at = format!("{}:{}", info.file, cx.ed.docs.p.line(i).unwrap_or(info.line));
    let l = Label::new(RichText::new(&at).monospace().size(11.0).color(theme::FAINT)).truncate().sense(Sense::click());
    if ui.add(l).on_hover_text("Open the file at this line").clicked() {
        cx.ed.open_file(&at);
    }
}
fn kind_name(i: &Info) -> &'static str {
    match i.kind {
        Kind::Root => "Scene settings",
        Kind::Table => match i.key.as_str() {
            "env" => "Light, weather and look",
            "camera" => "Camera at the start",
            "fire" => "The fire of the scene",
            "physics" => "Rules for loose bodies",
            _ => "Table",
        },
        Kind::Thing(k) => match k {
            ThingKind::Entity => "Thing",
            ThingKind::Place => "Many of the same, one per row",
            ThingKind::Prefab => "Prefab",
            ThingKind::Scatter => "Scatter",
            ThingKind::Light => "Light",
            ThingKind::Water => "Water",
            ThingKind::Mist => "Mist",
            ThingKind::Decal => "Decal",
            ThingKind::Indoor => "Room without light of the sky",
            ThingKind::Joint => "Joint between two things",
            ThingKind::Rope => "Rope or chain",
            ThingKind::Cloth => "Cloth",
            ThingKind::Volume => "Volume with its own gravity or wind",
            ThingKind::Vehicle => "Vehicle",
            ThingKind::Zone => "Zone",
        },
    }
}
/// Was keine Felder hat, lässt sich als Text ändern
fn source(ui: &mut Ui, cx: &mut Cx, i: Item) {
    let id = ui.scope_id().with(("source", i.thing.0));
    let now = cx.ed.docs.p.source(i.thing).unwrap_or_default();
    let mut t: String = ui.data(|d| d.get_temp(id)).unwrap_or(now.clone());
    let r = ui.add(egui::TextEdit::multiline(&mut t).code_editor().desired_width(f32::INFINITY));
    if r.has_focus() {
        ui.data_mut(|d| d.insert_temp(id, t));
    } else {
        ui.data_mut(|d| d.remove::<String>(id));
        if r.lost_focus() && t != now {
            cx.ed.edit("Change the text", |p| p.set_source(i.thing, &t));
        }
    }
}
/// Für Bereiche, die nur eine Tabelle zeigen, z. B. die Umgebung
pub fn table(docs: &Docs, key: &str) -> Option<Item> {
    let main = docs.main();
    docs.p.table(&main, key).map(Item::from)
}
