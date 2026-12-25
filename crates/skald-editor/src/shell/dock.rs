//! Andocken: Reiter ziehen, teilen, schließen, in eigene Fenster holen.
use crate::{
    editor::{Ask, Cx},
    named::Named,
    panel::{self, Home, PANELS, Panel},
    shell::Order,
    theme,
};
use egui::{
    Align, Color32, CornerRadius, Frame, Layout, Margin, Rect, Response, Stroke, Ui, UiBuilder, WidgetText, vec2,
};
use egui_tiles::{Behavior, Container, EditAction, TabState, Tile, TileId, Tiles, Tree, UiResponse};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// Ein offener Bereich
#[derive(Serialize, Deserialize)]
pub struct Pane {
    pub id: String,
    #[serde(default, skip_serializing_if = "Value::is_null")]
    state: Value,
    /// Gerade nach vorn geholt: Sein Reiter muss zu sehen sein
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
/// Vor dem Speichern: jeder Bereich gibt seinen Stand ab
pub fn store(t: &mut Tree<Pane>) {
    for x in t.tiles.tiles_mut() {
        if let Tile::Pane(p) = x {
            p.store();
        }
    }
}

pub struct Dock<'a, 'b> {
    pub cx: &'a mut Cx<'b>,
    /// Hauptfenster? Nur dort bleibt der letzte Bereich stehen
    pub main: bool,
    pub under: Option<String>,
}
impl Behavior<Pane> for Dock<'_, '_> {
    fn pane_ui(&mut self, ui: &mut Ui, _: TileId, pane: &mut Pane) -> UiResponse {
        let r = ui.max_rect();
        ui.painter().rect_filled(r, CornerRadius { nw: 0, ne: 0, sw: 6, se: 6 }, theme::PANEL);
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
        panel::find(&pane.id).map_or_else(|| pane.id.clone().into(), |p| format!("{}  {}", p.icon, p.title).into())
    }
    /// Nur der vordere Reiter hat ein Kreuz: So passen mehr nebeneinander, und keiner geht aus Versehen zu
    fn is_tab_closable(&self, tiles: &Tiles<Pane>, tile: TileId) -> bool {
        let up = tiles.parent_of(tile).and_then(|p| tiles.get(p));
        let front = !matches!(up, Some(Tile::Container(Container::Tabs(t))) if t.active != Some(tile));
        front && (!self.main || tiles.tiles().filter(|t| matches!(t, Tile::Pane(_))).count() > 1)
    }
    fn on_tab_button(&mut self, tiles: &mut Tiles<Pane>, tile: TileId, r: Response) -> Response {
        let Some(id) = tiles.get_pane(&tile).map(|p| p.id.clone()) else { return r };
        if let Some(Tile::Pane(p)) = tiles.get_mut(tile)
            && std::mem::take(&mut p.fresh)
        {
            r.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
        }
        if r.clicked() {
            self.cx.ed.keys.focus(&id);
        }
        r.context_menu(|ui| {
            if ui.button(format!("{}  Open in its own window", theme::icons::ARROW_SQUARE_OUT)).clicked() {
                self.cx.ed.ask(Ask::NewWindow(id.clone()));
                ui.close();
            }
        });
        match panel::find(&id) {
            Some(p) => r.on_hover_text(p.help),
            None => r,
        }
    }
    fn on_edit(&mut self, edit: EditAction) {
        if matches!(edit, EditAction::TileDropped | EditAction::TileResized) {
            self.cx.ed.prefs.layout_free = false;
        }
    }
    fn top_bar_right_ui(&mut self, tiles: &Tiles<Pane>, ui: &mut Ui, _: TileId, tabs: &egui_tiles::Tabs, _: &mut f32) {
        let front = tabs.active.and_then(|t| tiles.get_pane(&t));
        ui.named(egui::Role::Toolbar, front.and_then(|p| panel::find(&p.id)).map_or("", |p| p.title));
        if let Some(p) = front.and_then(|p| p.panel.as_ref()) {
            ui.add_space(4.0);
            p.bar(ui, self.cx);
        }
    }
    fn tab_bar_height(&self, _: &egui::Style) -> f32 {
        29.0
    }
    fn gap_width(&self, _: &egui::Style) -> f32 {
        4.0
    }
    fn min_size(&self) -> f32 {
        90.0
    }
    fn tab_title_spacing(&self, _: &egui::Visuals) -> f32 {
        10.0
    }
    fn close_button_outer_size(&self) -> f32 {
        15.0
    }
    fn close_button_inner_margin(&self) -> f32 {
        4.0
    }
    fn tab_bar_color(&self, _: &egui::Visuals) -> Color32 {
        theme::GAP
    }
    fn tab_bg_color(&self, _: &egui::Visuals, _: &Tiles<Pane>, _: TileId, s: &TabState) -> Color32 {
        if s.active { theme::PANEL } else { Color32::TRANSPARENT }
    }
    fn tab_outline_stroke(&self, _: &egui::Visuals, _: &Tiles<Pane>, _: TileId, _: &TabState) -> Stroke {
        Stroke::NONE
    }
    fn tab_bar_hline_stroke(&self, _: &egui::Visuals) -> Stroke {
        Stroke::NONE
    }
    fn tab_text_color(&self, _: &egui::Visuals, _: &Tiles<Pane>, _: TileId, s: &TabState) -> Color32 {
        if s.active { theme::BRIGHT } else { theme::WEAK }
    }
    fn resize_stroke(&self, ui: &Ui, id: egui::Id, state: egui::HighlightState) -> Stroke {
        ui.resize_line_stroke(id, state, Stroke::new(4.0, theme::GAP))
    }
    fn drag_preview_stroke(&self, _: &egui::Visuals) -> Stroke {
        Stroke::new(1.5, theme::ACCENT)
    }
    fn drag_preview_color(&self, _: &egui::Visuals) -> Color32 {
        theme::ACCENT.gamma_multiply(0.14)
    }
    fn simplification_options(&self) -> egui_tiles::SimplificationOptions {
        egui_tiles::SimplificationOptions { all_panes_must_have_tabs: true, ..Default::default() }
    }
}

impl Dock<'_, '_> {
    fn watch(&mut self, ui: &Ui, r: Rect, id: &str) {
        if ui.rect_contains_pointer(r) {
            self.under = Some(id.into());
            if ui.input(|i| i.pointer.any_pressed()) {
                self.cx.ed.keys.focus(id);
            }
        }
        if self.cx.ed.keys.window == id {
            ui.painter().hline(r.x_range().shrink(6.0), r.top(), Stroke::new(1.0, theme::ACCENT_DIM));
        }
    }
}
pub fn alone(t: &mut Tree<Pane>, id: &str, dock: &mut Dock, ui: &mut Ui) -> bool {
    let Some(tile) = t.tiles.iter().find_map(|(i, x)| matches!(x, Tile::Pane(p) if p.id == id).then_some(*i)) else {
        return false;
    };
    let Some(Tile::Pane(pane)) = t.tiles.get_mut(tile) else { return false };
    let all = ui.max_rect();
    let head = all.with_max_y(all.top() + 29.0);
    ui.painter().rect_filled(head, CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 }, theme::PANEL);
    let row = UiBuilder::new().max_rect(head.shrink2(vec2(10.0, 0.0))).layout(Layout::left_to_right(Align::Center));
    ui.scope_builder(row, |ui| {
        ui.named(egui::Role::Toolbar, panel::find(id).map_or("", |p| p.title));
        ui.label(dock.tab_title_for_pane(pane));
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

/// Bereich nach vorn holen. Rückgabe: Er ist in diesem Fenster offen
pub fn focus(t: &mut Tree<Pane>, id: &str) -> bool {
    for x in t.tiles.tiles_mut() {
        if let Tile::Pane(p) = x {
            p.fresh |= p.id == id;
        }
    }
    t.make_active(|_, x| matches!(x, Tile::Pane(p) if p.id == id))
}
/// Bereich neu öffnen, neben anderen mit demselben Zuhause
pub fn open(t: &mut Tree<Pane>, pane: Pane) {
    let id = pane.id.clone();
    // Was selten gebraucht wird, öffnet sich neben dem Bild
    let home = panel::find(&id).map_or(Home::Right, |p| if p.home == Home::Hidden { Home::Centre } else { p.home });
    let near = t.tiles.iter().find_map(|(i, x)| match x {
        Tile::Pane(p) if panel::find(&p.id).is_some_and(|p| p.home == home) => t.tiles.parent_of(*i),
        _ => None,
    });
    let new = t.tiles.insert_pane(pane);
    let to = near.or(t.root());
    match to {
        Some(to) => t.move_tile_to_container(new, to, usize::MAX, false),
        None => t.root = Some(new),
    }
    focus(t, &id);
}
/// Bereich herausnehmen, mit seinem Stand
pub fn take(t: &mut Tree<Pane>, id: &str) -> Option<Pane> {
    let tile = t.tiles.iter().find_map(|(i, x)| matches!(x, Tile::Pane(p) if p.id == id).then_some(*i))?;
    match t.remove_recursively(tile).into_iter().next()? {
        Tile::Pane(p) => Some(p),
        Tile::Container(_) => None,
    }
}
