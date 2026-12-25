//! Andocken: Reiter ziehen, teilen, schließen, in eigene Fenster holen.
use crate::{
    editor::{Ask, Cx},
    named::Named,
    panel::{self, Home, PANELS, Panel},
    theme,
};
use egui::{Color32, CornerRadius, Frame, Margin, Response, Stroke, Ui, WidgetText};
use egui_tiles::{Behavior, Container, TabState, Tile, TileId, Tiles, Tree, UiResponse};
use serde::{Deserialize, Serialize};
use serde_json::Value;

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
}
impl Behavior<Pane> for Dock<'_, '_> {
    fn pane_ui(&mut self, ui: &mut Ui, _: TileId, pane: &mut Pane) -> UiResponse {
        let r = ui.max_rect();
        ui.painter().rect_filled(r, CornerRadius { nw: 0, ne: 0, sw: 6, se: 6 }, theme::PANEL);
        let id = pane.id.clone();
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
        let badge = crate::play::badge(self.cx.ed, &pane.id);
        let title = |p: &panel::PanelInfo| format!("{}  {}{badge}", p.icon, p.title);
        panel::find(&pane.id).map_or_else(|| pane.id.clone(), title).into()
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

/// Übliche Anordnung: Baum links, Bild in der Mitte, Eigenschaften rechts, Bibliothek unten
pub fn standard(id: &str) -> Tree<Pane> {
    let mut t = Tiles::default();
    let mut tabs = |h: Home| {
        let all: Vec<_> = PANELS.iter().filter(|p| p.home == h).map(|p| t.insert_pane(Pane::new(p.id))).collect();
        (!all.is_empty()).then(|| t.insert_tab_tile(all))
    };
    let [left, mid, down, right] = [Home::Left, Home::Centre, Home::Bottom, Home::Right].map(&mut tabs);
    let mut column = egui_tiles::Linear::new(egui_tiles::LinearDir::Vertical, mid.into_iter().chain(down).collect());
    mid.into_iter().for_each(|m| column.shares.set_share(m, 0.72));
    down.into_iter().for_each(|m| column.shares.set_share(m, 0.28));
    let column = t.insert_container(Container::Linear(column));
    let row: Vec<TileId> = left.into_iter().chain([column]).chain(right).collect();
    let mut row = egui_tiles::Linear::new(egui_tiles::LinearDir::Horizontal, row);
    left.into_iter().for_each(|m| row.shares.set_share(m, 0.17));
    row.shares.set_share(column, 0.62);
    right.into_iter().for_each(|m| row.shares.set_share(m, 0.21));
    let root = t.insert_container(Container::Linear(row));
    Tree::new(egui::Id::unique(id), root, t)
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
