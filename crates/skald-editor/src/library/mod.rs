mod cards;
mod carry;
pub(crate) mod deed;
mod desk;
mod flat;
mod head;
mod index;
mod looks;
mod menu;
mod packs;
mod scan;
mod sheet;
mod side;
mod sprites;
mod thumbs;
mod tile;
mod uses;

pub use deed::moved;
pub use scan::{Entry, Library};
pub use thumbs::SIZE;
pub use uses::{uses, wears};

use crate::{
    action::Action,
    asset::{Asset, AssetKind},
    buttons::{Button, Context},
    drag::{self, Load},
    editor::Cx,
    named::Named,
    panel::{Home, Panel, PanelInfo},
    preview,
    prompt::Prompt,
    theme::{self, icons, widgets},
};
use cards::{Card, Spot, parent};
use egui::{FontId, Rect, ScrollArea, Sense, Ui, UiBuilder, vec2};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use tile::Did;

pub const PANELS: &[&PanelInfo] = &[&PANEL];
pub const PANEL: PanelInfo = PanelInfo {
    id: "library",
    title: "Files",
    icon: icons::FOLDER_OPEN,
    help: "Everything the game is made of: models, materials, prefabs, scenes, sounds, text files. Drag them anywhere",
    home: Home::Bottom,
    actions: ACTIONS,
    make: || Box::new(Files { size: 104.0, open: BTreeSet::from([String::new()]), ..Default::default() }),
};
const ACTIONS: &[Action] = &[
    Action::new("data.new", "New text file …", "", |cx| {
        let hint =
            "Folder and name: characters/wolf, items, numbers/waves. Scripts read it with data(\"numbers/waves\")";
        let here = &cx.ed.library.desk.here;
        let text = if here.is_empty() { String::new() } else { format!("{here}/") };
        cx.ed.prompt = Some(Prompt::new("New text file", hint, &text, crate::data::create));
    })
    .icon(icons::FILE_PLUS)
    .menu("Create"),
    Action::new("files.folder", "New folder …", "", deed::new_folder)
        .icon(icons::FOLDER_PLUS)
        .menu("Create")
        .when(deed::free),
    Action::new("files.rename", "Rename the chosen file …", "", deed::rename).icon(icons::TEXTBOX).when(deed::single),
    Action::new("files.move", "Move the chosen files …", "", deed::relocate)
        .icon(icons::FOLDER_OPEN)
        .when(deed::chosen),
    Action::new("files.delete", "Delete the chosen files …", "", deed::delete).icon(icons::TRASH).when(deed::chosen),
];
pub const BUTTONS: &[Button] = &[
    Button::new("files.rename", "Rename …").icon(icons::TEXTBOX).keys(&[(Context::Files, "F2")]),
    Button::new("files.delete", "Delete …").icon(icons::TRASH).keys(&[(Context::Files, "Delete")]),
];
pub const LIKE: &str = "like:";
const NARROW: f32 = 720.0;
const SLIM: f32 = 520.0;

type Of = (u64, u64, u64, u64, String, Spot);

#[derive(Default)]
struct Files {
    search: String,
    spot: Spot,
    size: f32,
    saved: Vec<String>,
    open: BTreeSet<String>,
    shut: BTreeSet<String>,
    anchor: Option<String>,
    hits: Vec<Card>,
    of: Option<Of>,
}
impl Panel for Files {
    fn margin(&self) -> i8 {
        0
    }
    fn state(&self) -> Value {
        json!({
            "spot": self.spot, "size": self.size, "saved": self.saved, "open": self.open, "shut": self.shut,
        })
    }
    fn restore(&mut self, v: &Value) {
        fn read<T: serde::de::DeserializeOwned>(v: &Value) -> Option<T> {
            serde_json::from_value(v.clone()).ok()
        }
        self.spot = read(&v["spot"]).unwrap_or_default();
        self.size = v["size"].as_f64().map_or(self.size, |s| s.clamp(64.0, 180.0) as f32);
        self.saved = read(&v["saved"]).unwrap_or_default();
        self.open = read(&v["open"]).unwrap_or_else(|| self.open.clone());
        self.shut = read(&v["shut"]).unwrap_or_default();
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if let Some(t) = cx.ed.sought("library") {
            (self.search, self.spot) = (t, Spot::All);
            cx.ed.data.file.clear();
        }
        self.arrive(cx);
        let mut area = ui.available_rect_before_wrap();
        let reads = !cx.ed.data.file.is_empty();
        let wide = (area.width() * 0.2).clamp(190.0, 280.0);
        if !reads {
            self.preview(ui, cx, &mut area);
        }
        let slim = area.width() < SLIM;
        if !slim && !reads || area.width() > NARROW {
            let side = area.with_max_x(area.left() + wide);
            ui.scope_builder(UiBuilder::new().max_rect(side), |ui| self.side(ui, cx));
            ui.painter().vline(side.right(), side.y_range(), egui::Stroke::new(1.0, theme::line()));
            area.set_left(side.right() + 1.0);
        }
        ui.scope_builder(UiBuilder::new().max_rect(area), |ui| {
            if !cx.ed.data.file.is_empty() {
                self.trail(ui, cx);
                return crate::data::ui(ui, cx);
            }
            self.head(ui, cx, slim);
            self.trail(ui, cx);
            self.find(cx);
            self.tiles(ui, cx);
        });
    }
}
impl Files {
    fn arrive(&mut self, cx: &mut Cx) {
        if let Some(spot) = cx.ed.library.desk.go.take() {
            if let Spot::Folder(dir) = &spot {
                let mut up = dir.as_str();
                while !up.is_empty() {
                    up = parent(up);
                    self.open.insert(up.into());
                }
            }
            (self.spot, self.search) = (spot, String::new());
            cx.ed.data.file.clear();
        }
        let index = &cx.ed.library.desk.index;
        if let Spot::Folder(dir) = &mut self.spot {
            while !index.busy() && !dir.is_empty() && index.folder(dir).is_none() {
                *dir = parent(dir).into();
            }
        }
        let l = &cx.ed.library;
        if matches!(&self.spot, Spot::Pack(name) if l.round > 0 && l.packs.iter().all(|p| p.name != *name)) {
            self.spot = Spot::All;
        }
        cx.ed.library.desk.here = if let Spot::Folder(dir) = &self.spot { dir.clone() } else { String::new() };
    }
    fn preview(&mut self, ui: &mut Ui, cx: &mut Cx, area: &mut Rect) {
        let turns = |a: &Asset| a.kind.stands() && a.kind != AssetKind::Sprite || a.kind == AssetKind::Material;
        let [Card { entry: Some(e), .. }] = &cx.ed.library.desk.picked[..] else { return };
        let a = e.asset.clone();
        let side = (area.height() - 34.0).min(320.0);
        if !turns(&a) || side < 90.0 || area.width() < side + 420.0 {
            return;
        }
        let r = area.with_min_x(area.right() - side - 16.0);
        area.set_right(r.left());
        ui.painter().vline(r.left(), r.y_range(), egui::Stroke::new(1.0, theme::line()));
        let head = r.with_max_y(r.top() + 26.0).shrink2(vec2(9.0, 0.0));
        let text = format!("{}  {}", a.kind.icon(), a.name);
        let left = egui::Align2::LEFT_CENTER;
        ui.painter().text(head.left_center(), left, text, FontId::proportional(12.5), theme::bright());
        let close = Rect::from_center_size(head.right_center() - vec2(6.0, 0.0), vec2(20.0, 20.0));
        let x = ui.interact(close, ui.scope_id().with("close"), Sense::click());
        x.named(egui::Role::Button, "Close the preview");
        let ink = if x.hovered() { theme::bright() } else { theme::faint() };
        ui.painter().text(close.center(), egui::Align2::CENTER_CENTER, icons::X, FontId::proportional(12.0), ink);
        if x.clicked() {
            cx.ed.library.desk.picked.clear();
        }
        preview::ui(ui, cx, &a, Rect::from_min_size(r.min + vec2(8.0, 26.0), vec2(side, side)));
    }
    fn find(&mut self, cx: &mut Cx) {
        let l = &cx.ed.library;
        let known = if self.search.starts_with(LIKE) { l.thumbs.known } else { 0 };
        let step = cx.ed.docs.p.step_id();
        let now = Some((l.round, known, l.desk.index.round, step, self.search.clone(), self.spot.clone()));
        if self.of != now {
            self.hits = cards::find(cx.ed, &self.spot, &self.search);
            self.of = now;
        }
    }
    fn tiles(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let area = ui.available_rect_before_wrap();
        let mut over = false;
        if self.hits.is_empty() {
            self.nothing(ui, cx);
        } else {
            let gap = 6.0;
            let size = vec2(self.size, self.size + 24.0);
            let wide = ui.available_width() - 16.0;
            let n = (((wide + gap) / (size.x + gap)) as usize).max(1);
            let rows = self.hits.len().div_ceil(n);
            ui.spacing_mut().item_spacing = vec2(gap, gap);
            let mut hit = None;
            let scroll = ScrollArea::vertical().auto_shrink(false).id_salt(format!("{:?}", self.spot));
            scroll.show_rows(ui, size.y, rows, |ui, range| {
                for r in range {
                    ui.horizontal(|ui| {
                        ui.add_space(8.0 - gap);
                        for (nr, c) in self.hits.iter().enumerate().skip(r * n).take(n) {
                            let on = cx.ed.library.desk.has(c);
                            match tile::ui(ui, cx, c, size, on) {
                                Did::Click => hit = Some(nr),
                                Did::Over => over = true,
                                Did::Nothing => {}
                            }
                        }
                    });
                }
            });
            if let Some(nr) = hit {
                self.pick(ui, cx, nr);
            }
        }
        let dir = match &self.spot {
            Spot::Folder(dir) => Some(dir.clone()),
            _ => matches!(drag::held(ui.ctx()), Some(Load::Objects(_))).then(|| "prefabs".to_string()),
        };
        if let Some(dir) = dir.filter(|_| !over) {
            carry::target(ui, cx, area, &dir);
        }
        tile::ghost(ui, cx);
    }
    fn nothing(&self, ui: &mut Ui, cx: &Cx) {
        let (icon, text) = if cx.ed.library.round == 0 || cx.ed.library.busy() {
            (icons::HOURGLASS_MEDIUM, "Looking through the files")
        } else if self.search.is_empty() && matches!(self.spot, Spot::Folder(_)) {
            (icons::FOLDER, "This folder is empty")
        } else {
            (icons::SQUARES_FOUR, "Nothing found")
        };
        let more =
            "New files in the folders of the game appear by themselves. Drop models into the window to import them";
        widgets::empty(ui, icon, text, more);
    }
    fn pick(&mut self, ui: &Ui, cx: &mut Cx, nr: usize) {
        let keys = ui.input(|i| i.modifiers);
        let (card, desk) = (&self.hits[nr], &mut cx.ed.library.desk);
        let from = self.anchor.as_ref().and_then(|a| self.hits.iter().position(|c| c.key() == *a));
        if let Some(from) = from.filter(|_| keys.shift) {
            desk.picked = self.hits[from.min(nr)..=from.max(nr)].to_vec();
            return;
        }
        if !keys.command {
            desk.picked = vec![card.clone()];
        } else if desk.has(card) {
            desk.picked.retain(|c| c.key() != card.key());
        } else {
            desk.picked.push(card.clone());
        }
        self.anchor = Some(card.key());
    }
}
pub fn step(ctx: &egui::Context, cx: &mut Cx) {
    let ed = &mut *cx.ed;
    ed.library.desk.index.pump(ed.docs.p.game(), ctx);
    sheet::ui(ctx, cx);
}
