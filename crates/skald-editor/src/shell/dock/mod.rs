mod picker;
pub(super) mod place;
mod tabs;

use crate::{
    editor::Cx,
    named::Named,
    panel::{self, Home, Panel},
    shell::Order,
    theme,
};
use egui::{
    Align, Color32, CornerRadius, Frame, Id, Layout, Margin, Rect, Response, Stroke, Ui, UiBuilder, WidgetText, vec2,
};
use egui_tiles::{Behavior, Container, EditAction, TabState, Tile, TileId, Tiles, Tree, UiResponse};
pub use picker::{ROOM, grid};
pub use place::Side;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Serialize, Deserialize)]
pub struct Pane {
    pub id: String,
    #[serde(default, skip_serializing_if = "Value::is_null")]
    state: Value,
    #[serde(skip)]
    fresh: bool,
    #[serde(skip)]
    panel: Option<Box<dyn Panel>>,
}
impl Pane {
    pub fn new(id: &str) -> Self {
        Self { id: id.into(), state: Value::Null, fresh: false, panel: None }
    }
    fn panel(&mut self) -> Option<&mut Box<dyn Panel>> {
        if self.panel.is_none() {
            let mut p = (panel::find(&self.id)?.make)();
            p.restore(&self.state);
            self.panel = Some(p);
        }
        self.panel.as_mut()
    }
    fn store(&mut self) {
        if let Some(p) = &self.panel {
            self.state = p.state();
        }
    }
}
pub fn store(t: &mut Tree<Pane>) {
    for x in t.tiles.tiles_mut() {
        if let Tile::Pane(p) = x {
            p.store();
        }
    }
}

pub struct Dock<'a, 'b> {
    pub cx: &'a mut Cx<'b>,
    pub main: bool,
    pub under: Option<String>,
    pub chosen: bool,
    pub cards: Vec<(TileId, bool)>,
}
impl Dock<'_, '_> {
    pub fn show(&mut self, t: &mut Tree<Pane>, ui: &mut Ui) {
        let plays = self.cx.ed.play.on();
        let card = |(i, x): (&TileId, &Tile<Pane>)| match x {
            Tile::Container(Container::Tabs(tabs)) => {
                let front = tabs.active.and_then(|a| t.tiles.get_pane(&a));
                Some((*i, plays && front.is_some_and(|p| p.id == "game")))
            }
            _ => None,
        };
        self.cards = t.tiles.iter().filter_map(card).collect();
        let moved = t.dragged_id(ui.ctx());
        t.ui(self, ui);
        if place::flatten(t, moved) {
            ui.ctx().request_repaint();
        }
    }
    fn watch(&mut self, ui: &Ui, r: Rect, id: &str) {
        if ui.rect_contains_pointer(r) {
            self.under = Some(id.into());
            let (pressed, released) = ui.input(|i| (i.pointer.any_pressed(), i.pointer.any_released()));
            if pressed || released && egui::DragAndDrop::has_any_payload(ui.ctx()) {
                self.cx.ed.keys.focus(id);
            }
        }
    }
}
impl Behavior<Pane> for Dock<'_, '_> {
    fn pane_ui(&mut self, ui: &mut Ui, _: TileId, pane: &mut Pane) -> UiResponse {
        let r = ui.max_rect();
        let round = tabs::ROUND as u8;
        ui.painter().rect_filled(r, CornerRadius { nw: 0, ne: 0, sw: round, se: round }, theme::panel());
        let id = pane.id.clone();
        self.watch(ui, r, &id);
        ui.push_id(&id, |ui| match pane.panel() {
            Some(p) => {
                ui.named(egui::Role::TabPanel, panel::find(&id).map_or("", |p| p.title));
                Frame::new().inner_margin(Margin::same(p.margin())).show(ui, |ui| {
                    ui.set_min_size(ui.available_size());
                    p.ui(ui, self.cx);
                });
            }
            None => theme::widgets::empty(ui, theme::icons::PLUGS, &format!("There is no panel '{id}'"), ""),
        });
        UiResponse::None
    }
    fn tab_title_for_pane(&mut self, pane: &Pane) -> WidgetText {
        panel::find(&pane.id).map_or(pane.id.as_str(), |p| p.title).into()
    }
    fn tab_title_for_tile(&mut self, tiles: &Tiles<Pane>, tile: TileId) -> WidgetText {
        tabs::front(tiles, tile).map_or_else(WidgetText::default, |p| self.tab_title_for_pane(p))
    }
    fn tab_ui(&mut self, tiles: &mut Tiles<Pane>, ui: &mut Ui, id: Id, tile: TileId, state: &TabState) -> Response {
        let Some(pane) = tabs::front(tiles, tile).map(|p| p.id.clone()) else {
            return ui.interact(Rect::NOTHING, id, egui::Sense::hover());
        };
        let badge = crate::play::badge(self.cx.ed, &pane);
        let known = panel::find(&pane);
        let r = tabs::tab(ui, id, known.map_or(&pane, |p| p.title), &badge, state);
        if let Some(Tile::Pane(p)) = tiles.get_mut(tile)
            && std::mem::take(&mut p.fresh)
        {
            r.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
        }
        if r.clicked() {
            self.chosen = true;
            self.cx.ed.keys.focus(&pane);
        }
        let alone = self.is_alone(tiles);
        if r.middle_clicked() && !alone {
            self.cx.ed.order(Order::Close(pane.clone()));
        }
        r.context_menu(|ui| tabs::menu(ui, self.cx, &pane, alone));
        r.on_hover_text(format!("{}\nDrag it to another place, or right click", known.map_or("", |p| p.help)))
    }
    fn tab_bar_trailing_ui(&mut self, tiles: &Tiles<Pane>, ui: &mut Ui, _: TileId, all: &egui_tiles::Tabs) {
        let any = all.active.or(all.children.first().copied());
        if let Some(pane) = any.and_then(|t| tabs::front(tiles, t)) {
            tabs::plus(ui, self.cx, &pane.id);
        }
    }
    fn on_edit(&mut self, edit: EditAction) {
        if matches!(edit, EditAction::TileDropped | EditAction::TileResized) {
            self.cx.ed.prefs.layout_free = false;
        }
    }
    fn top_bar_right_ui(&mut self, tiles: &Tiles<Pane>, ui: &mut Ui, _: TileId, all: &egui_tiles::Tabs, _: &mut f32) {
        let r = ui.max_rect();
        ui.painter().hline(r.x_range(), r.bottom() - 0.5, Stroke::new(1.0, theme::line()));
        let front = all.active.and_then(|t| tiles.get_pane(&t));
        ui.named(egui::Role::Toolbar, front.and_then(|p| panel::find(&p.id)).map_or("", |p| p.title));
        if let Some(p) = front {
            ui.add_space(6.0);
            tabs::dots(ui, self.cx, &p.id, self.is_alone(tiles));
            if let Some(own) = &p.panel {
                own.bar(ui, self.cx);
            }
        }
    }
    fn paint_on_top_of_tile(&self, g: &egui::Painter, _: &egui::Style, tile: TileId, r: Rect) {
        if let Some((_, hot)) = self.cards.iter().find(|c| c.0 == tile) {
            tabs::frame(g, r, Stroke::new(1.0, if *hot { theme::accent() } else { theme::line() }));
        }
    }
    fn paint_drag_preview(&self, _: &egui::Visuals, g: &egui::Painter, _: Option<Rect>, r: Rect) {
        let line = Stroke::new(2.0, theme::accent());
        g.rect(r, tabs::ROUND, theme::accent().gamma_multiply(0.24), line, egui::StrokeKind::Inside);
    }
    fn tab_bar_height(&self, _: &egui::Style) -> f32 {
        tabs::HIGH
    }
    fn gap_width(&self, _: &egui::Style) -> f32 {
        6.0
    }
    fn min_size(&self) -> f32 {
        90.0
    }
    fn tab_bar_color(&self, _: &egui::Visuals) -> Color32 {
        theme::panel()
    }
    fn resize_stroke(&self, ui: &Ui, id: Id, state: egui::HighlightState) -> Stroke {
        ui.resize_line_stroke(id, state, Stroke::new(4.0, theme::gap()))
    }
    fn simplification_options(&self) -> egui_tiles::SimplificationOptions {
        egui_tiles::SimplificationOptions { all_panes_must_have_tabs: true, ..Default::default() }
    }
}
pub fn alone(t: &mut Tree<Pane>, id: &str, dock: &mut Dock, ui: &mut Ui) -> bool {
    let Some(tile) = place::find(t, id) else { return false };
    let Some(Tile::Pane(pane)) = t.tiles.get_mut(tile) else { return false };
    let all = ui.max_rect();
    let head = all.with_max_y(all.top() + tabs::HIGH);
    ui.painter().rect_filled(head, 0.0, theme::panel());
    ui.painter().hline(head.x_range(), head.bottom() - 0.5, Stroke::new(1.0, theme::line()));
    let row = UiBuilder::new().max_rect(head.shrink2(vec2(10.0, 0.0))).layout(Layout::left_to_right(Align::Center));
    ui.scope_builder(row, |ui| {
        let title = panel::find(id).map_or("", |p| p.title);
        ui.named(egui::Role::Toolbar, title);
        ui.label(theme::strong(title).color(theme::bright()));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if theme::widgets::mini(ui, theme::icons::ARROWS_IN, "Show the other windows again").clicked() {
                dock.cx.ed.order(Order::Full);
            }
            if let Some(p) = &pane.panel {
                p.bar(ui, dock.cx);
            }
        });
    });
    let body = UiBuilder::new().max_rect(all.with_min_y(head.bottom()));
    ui.scope_builder(body, |ui| dock.pane_ui(ui, tile, pane));
    tabs::frame(ui.painter(), all, Stroke::new(1.0, theme::line()));
    true
}
pub fn adopt(t: &mut Tree<Pane>, old: &mut HashMap<String, Pane>) {
    for x in t.tiles.tiles_mut() {
        if let Tile::Pane(p) = x
            && let Some(own) = old.remove(&p.id)
        {
            *p = own;
        }
    }
}

pub fn focus(t: &mut Tree<Pane>, id: &str) -> bool {
    for x in t.tiles.tiles_mut() {
        if let Tile::Pane(p) = x {
            p.fresh |= p.id == id;
        }
    }
    t.make_active(|_, x| matches!(x, Tile::Pane(p) if p.id == id))
}
pub fn shows(t: &Tree<Pane>, id: &str) -> bool {
    t.active_tiles().into_iter().any(|i| t.tiles.get_pane(&i).is_some_and(|p| p.id == id))
}
pub fn open(t: &mut Tree<Pane>, pane: Pane) {
    let id = pane.id.clone();
    let home = panel::find(&id).map_or(Home::Right, |p| if p.home == Home::Hidden { Home::Centre } else { p.home });
    let like = |x: &Tile<Pane>| matches!(x, Tile::Pane(p) if panel::find(&p.id).is_some_and(|p| p.home == home));
    let near = t.tiles.iter().filter(|(_, x)| like(x)).filter_map(|(i, _)| t.tiles.parent_of(*i));
    let wide = |i: &TileId| t.tiles.rect(*i).map_or(0.0, |r| r.width());
    let near = near.max_by(|a, b| wide(a).total_cmp(&wide(b)).then(b.0.cmp(&a.0)));
    let new = t.tiles.insert_pane(pane);
    let to = near.or(t.root());
    match to {
        Some(to) => t.move_tile_to_container(new, to, usize::MAX, false),
        None => t.root = Some(new),
    }
    focus(t, &id);
}
pub fn take(t: &mut Tree<Pane>, id: &str) -> Option<Pane> {
    let tile = place::find(t, id)?;
    match t.remove_recursively(tile).into_iter().next()? {
        Tile::Pane(p) => Some(p),
        Tile::Container(_) => None,
    }
}
