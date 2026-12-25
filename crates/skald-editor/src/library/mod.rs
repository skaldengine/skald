//! Die Bibliothek: alles, was es im Spiel gibt, als Bilder. Von hier zieht man es in Bild und Felder.
mod flat;
mod looks;
mod scan;
mod sprites;
mod thumbs;
mod tile;

pub use scan::{Entry, Library};
pub use thumbs::SIZE;
pub use tile::{uses, wears};

use crate::named::Named;
use crate::{
    asset::{Asset, AssetKind},
    editor::Cx,
    fuzzy,
    panel::{Home, Panel, PanelInfo},
    preview,
    theme::{self, icons, widgets},
};
use egui::{Align, FontId, Frame, Layout, Margin, Rect, RichText, ScrollArea, Sense, Slider, Ui, vec2};
use serde_json::{Value, json};

pub const PANELS: &[&PanelInfo] = &[&PANEL];
pub const PANEL: PanelInfo = PanelInfo {
    id: "library",
    title: "Library",
    icon: icons::SQUARES_FOUR,
    help: "Models, sprites, materials, prefabs, characters, effects, textures, sounds: drag them into the picture",
    home: Home::Bottom,
    actions: &[],
    make: || Box::new(Shelf { size: 104.0, ..Default::default() }),
};
/// Davor im Suchfeld: nach Aussehen statt nach Namen
pub const LIKE: &str = "like:";

#[derive(Default)]
struct Shelf {
    search: String,
    /// `None`: alles
    kind: Option<AssetKind>,
    size: f32,
    /// Groß in der Vorschau rechts
    picked: Option<Asset>,
    /// Treffer und wofür sie gelten
    hits: Vec<Entry>,
    of: Option<(u64, u64, String, Option<AssetKind>)>,
}
impl Panel for Shelf {
    fn margin(&self) -> i8 {
        0
    }
    fn state(&self) -> Value {
        json!({ "kind": self.kind, "size": self.size })
    }
    fn restore(&mut self, v: &Value) {
        self.kind = serde_json::from_value(v["kind"].clone()).unwrap_or_default();
        self.size = v["size"].as_f64().map_or(self.size, |s| s.clamp(64.0, 180.0) as f32);
    }
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if let Some(t) = cx.ed.sought("library") {
            (self.search, self.kind) = (t, None);
        }
        let mut area = ui.available_rect_before_wrap();
        self.preview(ui, cx, &mut area);
        let side = area.with_max_x(area.left() + 146.0);
        ui.scope_builder(egui::UiBuilder::new().max_rect(side), |ui| self.kinds(ui, cx));
        ui.painter().vline(side.right(), side.y_range(), egui::Stroke::new(1.0, theme::LINE));
        ui.scope_builder(egui::UiBuilder::new().max_rect(area.with_min_x(side.right() + 1.0)), |ui| {
            self.head(ui);
            self.find(cx);
            self.tiles(ui, cx);
        });
    }
}
impl Shelf {
    /// Das Angeklickte groß und drehbar, wenn Platz dafür ist
    fn preview(&mut self, ui: &mut Ui, cx: &mut Cx, area: &mut Rect) {
        let turns = |a: &&Asset| a.kind.stands() && a.kind != AssetKind::Sprite || a.kind == AssetKind::Material;
        let Some(a) = self.picked.clone().filter(|a| turns(&a)) else { return };
        let side = (area.height() - 34.0).min(320.0);
        if side < 90.0 || area.width() < side + 420.0 {
            return;
        }
        let r = area.with_min_x(area.right() - side - 16.0);
        area.set_right(r.left());
        ui.painter().vline(r.left(), r.y_range(), egui::Stroke::new(1.0, theme::LINE));
        let head = r.with_max_y(r.top() + 26.0).shrink2(vec2(9.0, 0.0));
        let text = format!("{}  {}", a.kind.icon(), a.name);
        let left = egui::Align2::LEFT_CENTER;
        ui.painter().text(head.left_center(), left, text, FontId::proportional(12.5), theme::BRIGHT);
        let close = Rect::from_center_size(head.right_center() - vec2(6.0, 0.0), vec2(20.0, 20.0));
        let x = ui.interact(close, ui.scope_id().with("close"), Sense::click());
        x.named(egui::Role::Button, "Close the preview");
        let ink = if x.hovered() { theme::BRIGHT } else { theme::FAINT };
        ui.painter().text(close.center(), egui::Align2::CENTER_CENTER, icons::X, FontId::proportional(12.0), ink);
        if x.clicked() {
            self.picked = None;
        }
        let pic = Rect::from_min_size(r.min + vec2(8.0, 26.0), vec2(side, side));
        preview::ui(ui, cx, &a, pic);
    }
    fn kinds(&mut self, ui: &mut Ui, cx: &mut Cx) {
        Frame::new().inner_margin(Margin::same(6)).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            let n = |k: AssetKind| cx.ed.library.all.get(&k).map_or(0, |m| m.len());
            let all: usize = AssetKind::ALL.map(n).iter().sum();
            let list = std::iter::once((None, icons::SQUARES_FOUR, "Everything", all))
                .chain(AssetKind::ALL.map(|k| (Some(k), k.icon(), k.title(), n(k))));
            for (k, i, t, n) in list {
                if kind_row(ui, self.kind == k, i, t, n) {
                    self.kind = k;
                }
            }
        });
    }
    fn head(&mut self, ui: &mut Ui) {
        Frame::new().inner_margin(Margin { left: 8, right: 8, top: 6, bottom: 4 }).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.scope(|ui| {
                    ui.set_width((ui.available_width() - 130.0).clamp(80.0, 420.0));
                    widgets::search(ui, &mut self.search, "Search the library");
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().slider_width = 84.0;
                    let s = Slider::new(&mut self.size, 64.0..=180.0).show_value(false);
                    ui.add(s).on_hover_text("Size of the pictures");
                    ui.label(RichText::new(icons::IMAGE).size(12.0).color(theme::FAINT));
                });
            });
        });
    }
    fn find(&mut self, cx: &mut Cx) {
        let l = &mut cx.ed.library;
        let like = self.search.strip_prefix(LIKE).map(str::trim);
        let known = if like.is_some() { l.thumbs.known } else { 0 };
        let now = Some((l.round, known, self.search.clone(), self.kind));
        if self.of == now {
            return;
        }
        if let Some(name) = like {
            self.hits = similar(l, name, self.kind);
            self.of = now;
            return;
        }
        let kinds = l.all.iter().filter(|(k, _)| self.kind.is_none_or(|o| o == **k));
        let mut hits: Vec<(i32, &Entry)> = kinds
            .flat_map(|(_, m)| m.values())
            .filter_map(|e| Some((fuzzy::score(&self.search, &e.asset.name)?, e)))
            .collect();
        // Eigenes vor dem gemeinsamen Vorrat
        hits.sort_by_key(|(s, e)| (-s, !e.own));
        self.hits = hits.into_iter().map(|(_, e)| e.clone()).collect();
        self.of = now;
    }
    fn tiles(&mut self, ui: &mut Ui, cx: &mut Cx) {
        if self.hits.is_empty() {
            let (i, t) = if cx.ed.library.round == 0 || cx.ed.library.busy() {
                (icons::HOURGLASS_MEDIUM, "Looking through the files")
            } else {
                (icons::SQUARES_FOUR, "Nothing found")
            };
            let more =
                "New files in the folders of the game appear by themselves. Drop models into the window to import them";
            return widgets::empty(ui, i, t, more);
        }
        let gap = 6.0;
        let size = vec2(self.size, self.size + 24.0);
        let wide = ui.available_width() - 16.0;
        let n = (((wide + gap) / (size.x + gap)) as usize).max(1);
        let rows = self.hits.len().div_ceil(n);
        ui.spacing_mut().item_spacing = vec2(gap, gap);
        let area = ScrollArea::vertical().auto_shrink(false).id_salt(self.kind);
        area.show_rows(ui, size.y, rows, |ui, range| {
            for r in range {
                ui.horizontal(|ui| {
                    ui.add_space(8.0 - gap);
                    for e in self.hits.iter().skip(r * n).take(n) {
                        if tile::ui(ui, cx, e, size, self.picked.as_ref() == Some(&e.asset)) {
                            self.picked = Some(e.asset.clone());
                        }
                    }
                });
            }
        });
        tile::ghost(ui, cx);
    }
}
/// Alles derselben Art, das Ähnlichste zuerst. Ohne Bild steht es am Ende
fn similar(l: &mut Library, name: &str, kind: Option<AssetKind>) -> Vec<Entry> {
    let known = |k: &AssetKind| l.all.get(k).and_then(|m| m.get(name));
    let Some(to) = kind.iter().chain(&AssetKind::ALL).find_map(known).cloned() else { return vec![] };
    let all = l.all.get(&to.asset.kind).into_iter().flat_map(|m| m.values());
    let mut v: Vec<(f32, Entry)> = all.map(|e| (l.thumbs.distance(&to, e).unwrap_or(f32::MAX), e.clone())).collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v.into_iter().map(|e| e.1).collect()
}
fn kind_row(ui: &mut Ui, on: bool, icon: &str, title: &str, n: usize) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 23.0), Sense::click());
    resp.named(egui::Role::Row, title).on(on).holds(&n.to_string());
    let fill = match (on, resp.hovered()) {
        (true, _) => theme::SELECT,
        (_, true) => theme::HOVER,
        _ => egui::Color32::TRANSPARENT,
    };
    let g = ui.painter();
    g.rect_filled(r, 4.0, fill);
    let ink = if on { theme::ACCENT } else { theme::WEAK };
    let left = egui::Align2::LEFT_CENTER;
    g.text(r.left_center() + vec2(7.0, 0.0), left, icon, FontId::proportional(14.0), ink);
    let text = if on { theme::BRIGHT } else { theme::TEXT };
    g.text(r.left_center() + vec2(28.0, 0.0), left, title, FontId::proportional(12.5), text);
    let right = egui::Align2::RIGHT_CENTER;
    g.text(r.right_center() - vec2(6.0, 0.0), right, n.to_string(), FontId::proportional(10.5), theme::FAINT);
    resp.clicked()
}
