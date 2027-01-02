use super::{Dock, Pane, picker, place::Side};
use crate::{
    action,
    editor::{Ask, Cx},
    named::Named,
    panel,
    shell::{Order, menu::entry},
    theme::{self, icons},
};
use egui::{
    Align2, CornerRadius, FontId, Id, Mesh, Popup, Rect, Response, RichText, Role, Sense, Shape, Stroke, StrokeKind,
    Ui, pos2, vec2,
};
use egui_tiles::{TabState, Tile, TileId, Tiles};

pub const HIGH: f32 = 36.0;
pub const ROUND: f32 = 11.0;
const SIDE: f32 = 10.0;

pub(super) fn tab(ui: &mut Ui, id: Id, name: &str, badge: &str, state: &TabState) -> Response {
    let text = format!("{name}{badge}");
    let wide = ui.painter().layout_no_wrap(text.clone(), theme::bold(13.0), theme::text()).size().x;
    let (_, r) = ui.allocate_space(vec2(wide + 2.0 * SIDE, ui.available_height()));
    let resp = ui.interact(r, id, Sense::click_and_drag());
    resp.named(Role::Button, name).on(state.active);
    if state.is_being_dragged || !ui.is_rect_visible(r) {
        return resp;
    }
    let (font, ink) = match (state.active, resp.hovered()) {
        (true, _) => (theme::bold(13.0), theme::bright()),
        (_, true) => (FontId::proportional(13.0), theme::text()),
        _ => (FontId::proportional(13.0), theme::weak()),
    };
    let g = ui.painter();
    g.text(r.left_center() + vec2(SIDE, 0.0), Align2::LEFT_CENTER, text, font, ink);
    if state.active {
        let line = Rect::from_x_y_ranges(r.x_range().shrink(SIDE), r.bottom() - 2.0..=r.bottom());
        g.rect_filled(line, 1.0, theme::accent());
    }
    resp
}
pub(super) fn sign(ui: &mut Ui, icon: &str, name: &str) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
    resp.named(Role::Button, name);
    let hot = resp.hovered() || Popup::is_id_open(ui.ctx(), Popup::default_response_id(&resp));
    if hot {
        ui.painter().rect_filled(r, theme::ROUND, theme::raised());
    }
    let ink = if hot { theme::bright() } else { theme::weak() };
    ui.painter().text(r.center(), Align2::CENTER_CENTER, icon, FontId::proportional(14.0), ink);
    resp
}
pub(super) fn plus(ui: &mut Ui, cx: &mut Cx, beside: &str) {
    ui.add_space(2.0);
    let b = sign(ui, icons::PLUS, "Open a panel here");
    picker::popup(&b, cx, beside);
    b.on_hover_text("Open a panel here");
}
pub(super) fn dots(ui: &mut Ui, cx: &mut Cx, id: &str, alone: bool) {
    let b = sign(ui, icons::DOTS_THREE, "Move or close this panel");
    Popup::menu(&b).show(|ui| menu(ui, cx, id, alone));
    b.on_hover_text("Move or close this panel");
}
pub(super) fn menu(ui: &mut Ui, cx: &mut Cx, id: &str, alone: bool) {
    let title = panel::find(id).map_or(id, |p| p.title);
    ui.set_width(232.0);
    ui.label(RichText::new(format!("Move {title} to")).size(12.0).color(theme::weak()));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for side in Side::ALL {
            if spot(ui, side).clicked() {
                cx.ed.order(Order::Move(id.into(), side));
                ui.close();
            }
        }
    });
    ui.separator();
    let keys = action::find("window.full").map(|a| cx.ed.keys.text(a)).unwrap_or_default();
    let line = |ui: &mut Ui, icon: &str, text: &str, keys: &str, on: bool| {
        let hit = ui.add_enabled_ui(on, |ui| entry(ui, icon, text, keys)).inner.clicked();
        if hit {
            ui.close();
        }
        hit
    };
    if line(ui, icons::ARROW_SQUARE_OUT, "Open in its own window", "", !alone) {
        cx.ed.ask(Ask::NewWindow(id.into()));
    }
    if line(ui, icons::ARROWS_OUT, "Fill the screen", &keys, true) {
        cx.ed.order(Order::Fill(id.into()));
    }
    ui.separator();
    if line(ui, icons::X, "Close", "", !alone) {
        cx.ed.order(Order::Close(id.into()));
    }
}
fn spot(ui: &mut Ui, side: Side) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(55.0, 54.0), Sense::click());
    resp.named(Role::Button, side.title());
    let hot = resp.hovered();
    let g = ui.painter();
    if hot {
        g.rect_filled(r, 8.0, theme::raised());
    }
    let at = Rect::from_center_size(pos2(r.center().x, r.top() + 20.0), vec2(40.0, 28.0));
    let part = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(at.min + vec2(x, y), vec2(w, h));
    for (own, part) in [
        (Side::Left, part(0.0, 0.0, 10.0, 28.0)),
        (Side::Middle, part(12.0, 0.0, 16.0, 18.0)),
        (Side::Bottom, part(12.0, 20.0, 16.0, 8.0)),
        (Side::Right, part(30.0, 0.0, 10.0, 28.0)),
    ] {
        let rest = if hot { theme::edge() } else { theme::hover() };
        g.rect_filled(part, 2.0, if own == side { theme::accent() } else { rest });
    }
    let ink = if hot { theme::bright() } else { theme::weak() };
    g.text(pos2(r.center().x, r.bottom() - 9.0), Align2::CENTER_CENTER, side.title(), FontId::proportional(11.5), ink);
    resp
}
pub(super) fn frame(g: &egui::Painter, r: Rect, line: Stroke) {
    let mut mask = Mesh::default();
    let back = theme::gap();
    for (corner, x, y) in [
        (r.left_top(), 1.0, 1.0),
        (r.right_top(), -1.0, 1.0),
        (r.right_bottom(), -1.0, -1.0),
        (r.left_bottom(), 1.0, -1.0),
    ] {
        let first = mask.vertices.len() as u32;
        mask.colored_vertex(corner, back);
        for step in 0..=8 {
            let turn = step as f32 / 8.0 * std::f32::consts::FRAC_PI_2;
            let (sin, cos) = turn.sin_cos();
            mask.colored_vertex(corner + vec2(x * ROUND * (1.0 - cos), y * ROUND * (1.0 - sin)), back);
        }
        (1..=8).for_each(|k| mask.add_triangle(first, first + k, first + k + 1));
    }
    g.add(Shape::mesh(mask));
    g.rect_stroke(r, CornerRadius::same(ROUND as u8), line, StrokeKind::Inside);
}
impl Dock<'_, '_> {
    pub(super) fn is_alone(&self, tiles: &Tiles<Pane>) -> bool {
        self.main && tiles.tiles().filter(|t| matches!(t, Tile::Pane(_))).count() < 2
    }
}
pub(super) fn front(tiles: &Tiles<Pane>, tile: TileId) -> Option<&Pane> {
    match tiles.get(tile)? {
        Tile::Pane(p) => Some(p),
        Tile::Container(c) => c.active_children(tiles).find_map(|c| front(tiles, c)),
    }
}
