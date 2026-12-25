//! Ein Satz Kacheln in seinem Bild: welche Stelle wozu gehört, was fest ist, und ein Stück Karte zum Ausprobieren.
mod details;
mod firm;
mod read;
mod sheet;
mod trial;

use super::table::View;
use crate::named::Named;
use crate::{
    action::Action,
    data,
    editor::Cx,
    fuzzy,
    graph::sheet::file_name,
    inspector::schema::Field,
    panel::{Home, Panel, PanelInfo},
    prompt::Prompt,
    theme::{self, icons, widgets},
};
use egui::{Color32, ComboBox, FontId, Rect, ScrollArea, Sense, Stroke, Ui, UiBuilder, pos2, vec2};
use read::Set;
use skald_core::{files, scene::flat2d::ENDINGS, scene::flat2d::tiles::TileSet};
use skald_edit::{Project, json};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

pub const PANEL: PanelInfo = PanelInfo {
    id: "tileset",
    title: "Tile set",
    icon: icons::GRID_FOUR,
    help: "The tiles of a 2D map in their picture: which place is what, what is solid, and a piece of map to try them",
    // Neben dem Bild: Ein Spiel in 3D braucht ihn nie, und er braucht Platz
    home: Home::Hidden,
    actions: ACTIONS,
    make: || Box::new(Panels),
};
const ACTIONS: &[Action] = &[
    Action::new("tileset.new", "New tile set …", "", |cx| {
        let hint = "Its picture has the same name and lies beside it: tiles/<name>.png, or .aseprite";
        cx.ed.prompt = Some(Prompt::new("New tile set", hint, "", create));
    })
    .icon(icons::GRID_FOUR)
    .menu("Create"),
    Action::new("tileset.tile", "New tile …", "", |cx| {
        let hint = "What is it called? Scripts and other tiles use this name";
        cx.ed.prompt = Some(Prompt::new("New tile", hint, "", create_tile));
    })
    .icon(icons::PLUS)
    .when(|cx| !cx.ed.flat.sets.file.is_empty()),
];
/// So lange zählt es, wenn das Spiel einen Satz nicht lesen konnte. Jeder Versuch liest sein ganzes Bild
const AGAIN: Duration = Duration::from_secs(1);

#[derive(Default)]
pub struct Sets {
    /// Datei ohne Ordner und Endung
    file: String,
    /// Gewählte Kachel, leer: der ganze Satz
    tile: String,
    view: View,
    /// Zuletzt angeklickte Spalte und Reihe
    cell: Option<[u32; 2]>,
    /// Ein Klick auf eine andere Kachel gibt ihr die Form der gewählten
    copy: bool,
    /// Ohne feste Flächen über dem Bild
    bare: bool,
    trial: trial::Trial,
    find: String,
    read: Option<(u64, Result<Arc<Set>, String>)>,
    fields: Option<(u64, String, Arc<Vec<Field>>)>,
    failed: Option<(u64, Instant, String)>,
}
impl Sets {
    fn path(&self) -> String {
        format!("tiles/{}.toml", self.file)
    }
    fn open(&mut self, file: &str, tile: &str) {
        if self.file != file {
            *self = Self { file: file.into(), bare: self.bare, ..Default::default() };
        }
        self.tile = tile.into();
    }
}
impl crate::Editor {
    /// `tiles/cave.toml` hier zeigen, mit dieser Kachel. `false`: gehört nicht hierher
    pub fn open_tiles(&mut self, file: &str, tile: &str) -> bool {
        let Some(n) = file.strip_prefix("tiles/").and_then(|f| f.strip_suffix(".toml")) else { return false };
        self.flat.sets.open(n, tile);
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
    let file = format!("tiles/{name}.toml");
    let done = cx.ed.edit(&format!("New tile set {name}"), |p| {
        p.create(&file)?;
        let root = p.root(&file).ok_or_else(|| anyhow::anyhow!("{file} is gone"))?;
        p.set(root, "size", json!(16))
    });
    if done.is_some() {
        cx.ed.open_tiles(&file, "");
    }
}
fn create_tile(cx: &mut Cx, name: &str) {
    let Some(name) = file_name(name) else { return };
    let (file, at) = (cx.ed.flat.sets.path(), cx.ed.flat.sets.cell.unwrap_or_default());
    let mut v = data::new_tile(&cx.ed.docs.p, &file, "tile.*").unwrap_or_else(|| json!({ "solid": true }));
    v["at"] = json!(at);
    let key = format!("tile.{}", data::quoted(&name));
    if cx.ed.edit(&format!("New tile {name}"), |p| data::put(p, &file, &key, false, v)).is_some() {
        cx.ed.flat.sets.tile = name;
    }
}
/// Bilder in `tiles/`, die noch niemand benutzt: `rocks` für `tiles/rocks.png`
fn loose(p: &Project, sets: &[String]) -> Vec<String> {
    let dir = p.game().join("tiles");
    let good = |f: &std::path::PathBuf| f.extension().is_some_and(|e| ENDINGS.iter().any(|k| e == *k));
    let name = |f: std::path::PathBuf| Some(f.strip_prefix(&dir).ok()?.with_extension("").to_str()?.replace('\\', "/"));
    let mut v: Vec<String> = files::walk(&dir).into_iter().filter(good).filter_map(name).collect();
    // `cave_n` sind Normalen
    v.retain(|n| !sets.contains(n) && !n.ends_with("_n") && !n.ends_with("_glow"));
    v.sort();
    v.dedup();
    v
}

struct Panels;
impl Panel for Panels {
    fn margin(&self) -> i8 {
        0
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        head(ui, cx);
        let file = cx.ed.flat.sets.path();
        if cx.ed.flat.sets.file.is_empty() || cx.ed.docs.p.open(&file).is_err() {
            cx.ed.flat.sets.file.clear();
            return widgets::empty(ui, icons::GRID_FOUR, "No tile set is open", "Choose one above, or make a new one");
        }
        let s = match set(cx) {
            Ok(s) => s,
            Err(e) => return widgets::empty(ui, icons::WARNING, "This tile set cannot be read", &e),
        };
        if s.find(&cx.ed.flat.sets.tile).is_none() {
            cx.ed.flat.sets.tile.clear();
        }
        let crisp = s.desc.size.iter().all(|s| *s <= 64);
        let art = s.picture.as_ref().and_then(|p| cx.ed.flat.arts.file(ui.ctx(), p, crisp));
        let area = ui.available_rect_before_wrap();
        let (left, rest) = area.split_left_right_at_x(area.left() + 150.0);
        let (mid, right) = rest.split_left_right_at_x(rest.right() - (rest.width() * 0.36).clamp(250.0, 400.0));
        let line = Stroke::new(1.0, theme::LINE);
        ui.painter().vline(left.right(), area.y_range(), line);
        ui.painter().vline(right.left(), area.y_range(), line);
        let part = |ui: &mut Ui, r: Rect, f: &mut dyn FnMut(&mut Ui)| {
            ui.scope_builder(UiBuilder::new().max_rect(r), |ui| f(ui));
        };
        part(ui, left, &mut |ui| list(ui, cx, &s, art.as_ref()));
        part(ui, mid, &mut |ui| match &art {
            Some(a) => sheet::ui(ui, cx, &s, a),
            None => {
                let more = format!("Put it at tiles/{}.png, or name it with image", cx.ed.flat.sets.file);
                widgets::empty(ui, icons::IMAGE, "The picture is missing", &more);
            }
        });
        part(ui, right.shrink2(vec2(8.0, 6.0)), &mut |ui| details::ui(ui, cx, &s, art.as_ref()));
    }
}
/// Der Satz, neu gelesen nach jeder Änderung
fn set(cx: &mut Cx) -> Result<Arc<Set>, String> {
    let (at, p) = (cx.ed.docs.p.revision(), &cx.ed.docs.p);
    let s = &mut cx.ed.flat.sets;
    if s.read.as_ref().is_none_or(|r| r.0 != at) {
        s.read = Some((at, read::read(p, &s.file).map(Arc::new).map_err(|e| format!("{e:#}"))));
    }
    s.read.as_ref().unwrap().1.clone()
}
/// Der Satz, wie ihn das Spiel zeichnet
fn laid(cx: &mut Cx) -> Result<Arc<TileSet>, String> {
    let (at, s) = (cx.ed.docs.p.revision(), &mut cx.ed.flat.sets);
    let Some(l) = &cx.live else { return Err("The game is still loading".into()) };
    if let Some(f) = s.failed.as_ref().filter(|f| f.0 == at && f.1.elapsed() < AGAIN) {
        return Err(f.2.clone());
    }
    let done = l.a.shelf.tiles(&s.file).map(|l| l.set.clone()).map_err(|e| format!("{e:#}"));
    s.failed = done.as_ref().err().map(|e| (at, Instant::now(), e.clone()));
    done
}
fn head(ui: &mut Ui, cx: &mut Cx) {
    ui.add_space(3.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        ui.add_space(6.0);
        choose(ui, cx);
        if cx.ed.flat.sets.file.is_empty() {
            return;
        }
        if widgets::mini(ui, icons::PLUS, "New tile, at the place you clicked last").clicked() {
            cx.ed.run("tileset.tile");
        }
        ui.separator();
        let s = &mut cx.ed.flat.sets;
        if widgets::tool(ui, true, !s.bare, theme::icon(icons::WALL), "Show what is solid", 26.0).clicked() {
            s.bare = !s.bare;
        }
        if widgets::mini(ui, icons::CORNERS_OUT, "The whole picture").clicked() {
            s.view = View::default();
        }
        if widgets::mini(ui, icons::FILE_TEXT, "All of this file as fields").clicked() {
            let file = s.path();
            cx.ed.open_data(&file);
        }
    });
    ui.add_space(2.0);
}
fn choose(ui: &mut Ui, cx: &mut Cx) {
    let now = cx.ed.flat.sets.file.clone();
    let shown = if now.is_empty() { "Choose a tile set" } else { &now };
    let (mut open, mut new) = (None, None);
    let list =
        ComboBox::from_id_salt("sets").width(150.0).selected_text(shown).icon(widgets::caret).show_ui(ui, |ui| {
            let sets = data::tile_sets(&cx.ed.docs.p);
            for n in &sets {
                if ui.selectable_label(*n == now, n).clicked() {
                    open = Some(n.clone());
                }
            }
            for n in loose(&cx.ed.docs.p, &sets) {
                if ui.selectable_label(false, format!("{}  New from the picture {n}", icons::PLUS)).clicked() {
                    new = Some(n);
                }
            }
            if ui.selectable_label(false, format!("{}  New tile set …", icons::PLUS)).clicked() {
                cx.ed.run("tileset.new");
            }
        });
    list.response.named(egui::Role::ComboBox, "Tile set");
    if let Some(n) = open {
        cx.ed.flat.sets.open(&n, "");
    }
    if let Some(n) = new {
        begin(cx, &n);
    }
}
fn list(ui: &mut Ui, cx: &mut Cx, s: &Set, art: Option<&super::Art>) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.add_space(5.0);
        ui.set_width(140.0);
        widgets::search(ui, &mut cx.ed.flat.sets.find, "Search");
    });
    let (q, now) = (cx.ed.flat.sets.find.clone(), cx.ed.flat.sets.tile.clone());
    ScrollArea::vertical().auto_shrink(false).id_salt("list").show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut row = |ui: &mut Ui, name: &str, shown: &str, sign: &str, draw: &dyn Fn(&Ui, Rect)| {
            let (r, a) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::click());
            a.named(egui::Role::Row, shown).on(name == now);
            let back = match (name == now, a.hovered()) {
                (true, _) => theme::SELECT,
                (_, true) => theme::HOVER,
                _ => Color32::TRANSPARENT,
            };
            ui.painter().rect_filled(r, 0.0, back);
            draw(ui, Rect::from_center_size(pos2(r.left() + 19.0, r.center().y), vec2(20.0, 20.0)));
            let t = widgets::cut(ui, shown, 12.0, theme::TEXT, r.width() - 58.0);
            ui.painter().galley(pos2(r.left() + 35.0, r.center().y - t.size().y / 2.0), t, theme::TEXT);
            let end = r.right_center() - vec2(8.0, 0.0);
            ui.painter().text(end, egui::Align2::RIGHT_CENTER, sign, FontId::monospace(12.0), theme::FAINT);
            if a.clicked() {
                cx.ed.flat.sets.tile = name.into();
            }
        };
        row(ui, "", "The whole set", "", &|ui, r| {
            let font = FontId::proportional(14.0);
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, icons::GRID_FOUR, font, theme::WEAK);
        });
        for t in s.tiles.iter().filter(|t| fuzzy::score(&q, &t.name).is_some()) {
            row(ui, &t.name, &t.name, &t.d.key, &|ui, r| {
                let Some(a) = art else { return };
                let from = s.rect([t.d.at[0], t.d.at[1], 1, 1]);
                let at = |p: egui::Pos2| pos2(p.x / a.size.x, p.y / a.size.y);
                let r = Rect::from_center_size(r.center(), r.size() * from.size() / from.size().max_elem());
                ui.painter().image(a.tex.id(), r, Rect::from_min_max(at(from.min), at(from.max)), Color32::WHITE);
            });
        }
    });
}
