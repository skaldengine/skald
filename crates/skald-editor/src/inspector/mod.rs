//! Eigenschaften der Auswahl. Die Felder kommen aus den Typen der Engine, neue Schlüssel erscheinen von selbst.
mod colors;
mod curve;
mod fits;
pub mod form;
pub mod help;
pub mod hints;
mod kinds;
mod list;
mod many;
pub mod names;
mod numbers;
pub mod objects;
pub mod parts;
pub mod pick;
mod points;
pub mod ramp;
pub mod schema;
pub(crate) mod shade;
pub mod slide;
mod solid;
mod strict;
mod sum;
pub mod text;
mod thing;
pub mod value;
mod values;

use crate::{
    docs::Docs,
    editor::Cx,
    panel::{Home, Panel, PanelInfo},
    theme::{self, icons, widgets},
};
use egui::{Label, RichText, ScrollArea, Sense, Ui};
use skald_edit::{Info, Item, Kind, ThingId, ThingKind};
use std::sync::Arc;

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
    /// Felder aus der Anleitung, neu nach jeder Änderung
    manual: Option<(ThingId, u64, Arc<Vec<schema::Field>>)>,
    kinds: kinds::Kinds,
    objects: objects::Form,
}
impl Inspector {
    fn manual(&mut self, cx: &Cx, info: &Info) -> Arc<Vec<schema::Field>> {
        let r = cx.ed.docs.p.revision();
        match &self.manual {
            Some(m) if (m.0, m.1) == (info.id, r) => m.2.clone(),
            _ => {
                let all = Arc::new(crate::data::manual(&cx.ed.docs.p, info));
                self.manual = Some((info.id, r, all.clone()));
                all
            }
        }
    }
}
impl Inspector {
    /// Was Dinge verschiedener Art gemeinsam haben
    fn shared(&mut self, ui: &mut Ui, cx: &mut Cx, all: &[kinds::Group]) {
        let items: Vec<Item> = all.iter().flat_map(|g| g.items.iter().copied()).collect();
        let fields = kinds::common(all);
        if fields.is_empty() {
            let more = "These kinds have no field in common. Choose one of them above";
            return widgets::empty(ui, icons::SLIDERS_HORIZONTAL, "Nothing in common", more);
        }
        ui.add_space(4.0);
        widgets::search(ui, &mut self.filter, "Filter the fields");
        ui.add_space(4.0);
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| form::show(ui, cx, &items, &fields, &self.filter));
    }
}
impl Panel for Inspector {
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if let Some(t) = cx.ed.sought("inspector") {
            self.filter = t;
        }
        let groups = kinds::groups(&cx.ed.docs.p, cx.ed.select.items());
        if groups.is_empty() {
            widgets::empty(
                ui,
                icons::CURSOR_CLICK,
                "Nothing selected",
                "Click something in the picture or in the outline",
            );
            return;
        }
        let Some(kinds::Group { info, items: group }) = self.kinds.ui(ui, &groups).map(|k| &groups[k]) else {
            return self.shared(ui, cx, &groups);
        };
        let last = group[group.len() - 1];
        if cx.ed.docs.p.object_at(last).is_some() {
            return self.objects.ui(ui, cx, group, &mut self.filter);
        }
        let all = groups.iter().map(|g| g.items.len()).sum();
        head(ui, cx, last, info, group.len(), all);
        ui.add_space(4.0);
        widgets::search(ui, &mut self.filter, "Filter the fields");
        ui.add_space(4.0);
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let one = group.len() == 1 && info.kind == Kind::Thing(ThingKind::Prefab);
            if one && parts::ui(ui, cx, last.thing, &self.filter) {
                return;
            }
            let fields = schema::fields(info.kind, &info.key);
            if !fields.is_empty() {
                return form::show(ui, cx, group, fields, &self.filter);
            }
            let all = self.manual(cx, info);
            if !all.is_empty() {
                form::show(ui, cx, group, &all, &self.filter);
                ui.add_space(6.0);
                if !widgets::section(ui, "As text", icons::CODE, false, |_| {}) {
                    return;
                }
            }
            source(ui, cx, last);
        });
    }
}
fn head(ui: &mut Ui, cx: &mut Cx, i: Item, info: &Info, alike: usize, all: usize) {
    let kind = kind_name(info);
    ui.horizontal(|ui| {
        let icon = crate::beside::look(info, cx.ed.docs.p.values(info.id)).map_or(icons::of_kind(&info.key), |l| l.1);
        ui.label(theme::icon(icon).size(20.0).color(theme::ACCENT));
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
        Kind::Root if i.file.starts_with("lands/") => "Land",
        Kind::Root if i.file.starts_with("tracks/") => "Track",
        Kind::Root => "Scene settings",
        Kind::Table if i.file.starts_with("lands/") => match i.key.as_str() {
            "layer" => "Layer of the land",
            "spline" => "Line through the land",
            "volume" => "Cave or rock",
            "ground" => "What the ground is made of",
            "biome" => "What grows there",
            "region" => "Region",
            _ => "Table",
        },
        Kind::Table if i.file.starts_with("tracks/") => match i.key.as_str() {
            "grid" => "Starting grid",
            "lines" => "Lines on the road",
            "kerb" => "Kerb",
            "wall" => "Barrier",
            "patch" => "Run-off beside the road",
            "materials" => "Materials of the track",
            _ => "Table",
        },
        Kind::Table => match i.key.as_str() {
            "canvas" => "Picture of a 2D scene",
            "layer" => "Layer of a 2D scene",
            "map" => "Tiles",
            "pool" => "Water seen from the side",
            "air" => "Fog, rain or leaves",
            "link" => "Joint between two bodies",
            "env" => "Light, weather and look",
            "camera" => "Camera at the start",
            "fire" => "The fire of the scene",
            "key_light" => "Light that follows the figures",
            "physics" => "Rules for loose bodies",
            "traffic" => "Cars on the roads",
            "compute" => "Step with a memory, from a shader of the game",
            "screen" => "Step over the whole picture, from a shader of the game",
            _ => "Table",
        },
        Kind::Thing(k) => match k {
            ThingKind::Object => "Object",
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
