//! Was an einer Kachel fest ist: ihr Umriss über dem Bild, und die Knöpfe und Griffe, die ihn ändern.
use super::read::{One, Set};
use crate::named::Named;
use crate::{
    editor::Cx,
    flat2d::Art,
    inspector::value::tidy,
    theme::{self, icons, widgets},
};
use egui::{Color32, Painter, Pos2, Rect, RichText, Sense, Shape as Ink, Stroke, Ui, UiBuilder, pos2, vec2};
use glam::Vec2;
use skald_core::scene::flat2d::tiles::{Shape, TileDesc};
use skald_edit::{Value, json};

/// Kantenlänge des großen Bildes
const SIDE: f32 = 132.0;

/// Mitte der Zelle und Größe eines Punktes, wenn das ganze Bild der Kachel bei `r` steht. Hohe Bilder ragen über ihre
/// Zelle hinaus
fn cell(s: &Set, r: Rect) -> (Pos2, f32) {
    let ([w, h], [x, y]) = (s.desc.size.map(|v| v as f32), s.desc.offset.map(|v| v as f32));
    let k = r.width() / w;
    (r.left_top() + vec2(w * 0.5 - x, h + y - s.grid.cell.y * 0.5) * k, k)
}
/// Ecken um die Mitte der Zelle, y nach oben
fn corners(s: &Set, shape: Shape) -> Vec<Vec2> {
    let (half, high) = (s.grid.cell * 0.5, s.grid.cell.y);
    match shape {
        Shape::None => vec![],
        Shape::Full => s.grid.outline(),
        Shape::Slope(l, r) => {
            let at = |x: f32, y: f32| Vec2::new(x, y * high - half.y);
            let all = [at(-half.x, 0.0), at(half.x, 0.0), at(half.x, r), at(-half.x, l)];
            // Eine Seite ohne Höhe ist nur eine Ecke
            all.into_iter().enumerate().filter(|(i, _)| [1.0, 1.0, r, l][*i] > 0.0).map(|a| a.1).collect()
        }
    }
}
/// `r`: Bild der Kachel im Fenster
pub fn draw(g: &Painter, s: &Set, d: &TileDesc, r: Rect, strong: bool) {
    let all = corners(s, d.solid);
    if all.len() < 3 {
        return;
    }
    let (mid, k) = cell(s, r);
    let at = |v: Vec2| mid + vec2(v.x, -v.y) * k;
    let ink = if d.one_way { theme::GOOD } else { theme::LINK };
    let line = Stroke::new(if strong { 2.0 } else { 1.0 }, ink);
    if d.one_way {
        // Trägt nur von oben: eine Linie, darunter ein Hauch
        let top = match d.solid {
            Shape::Slope(l, r) => [l, r],
            _ => [1.0, 1.0],
        };
        let (x, y) = (s.grid.cell.x * 0.5, |h: f32| (h - 0.5) * s.grid.cell.y);
        g.line_segment([at(Vec2::new(-x, y(top[0]))), at(Vec2::new(x, y(top[1])))], line);
    }
    let fill = ink.gamma_multiply(if d.one_way { 0.10 } else { 0.24 });
    let edge = if d.one_way { Stroke::NONE } else { line };
    g.add(Ink::convex_polygon(all.into_iter().map(at).collect(), fill, edge));
}
/// So steht es im Text
fn said(l: f32, r: f32) -> Value {
    match (l, r) {
        _ if l <= 0.0 && r <= 0.0 => json!(false),
        _ if l >= 1.0 && r >= 1.0 => json!(true),
        _ if l <= 0.0 && r >= 1.0 => json!("/"),
        _ if l >= 1.0 && r <= 0.0 => json!("\\"),
        _ => json!([tidy(l as f64), tidy(r as f64)]),
    }
}
fn heights(s: Shape) -> [f32; 2] {
    match s {
        Shape::None => [0.0; 2],
        Shape::Full => [1.0; 2],
        Shape::Slope(l, r) => [l, r],
    }
}
/// `false` ist die Vorgabe und steht nicht da
fn put(p: &mut skald_edit::Project, t: &One, key: &str, v: Value) -> anyhow::Result<()> {
    if v == false { p.unset(t.id, &t.path(key)) } else { p.set(t.id, &t.path(key), v) }
}
/// Einer Kachel dieselbe Form geben wie einer anderen
pub fn copy(cx: &mut Cx, from: &One, to: &One) {
    let [l, r] = heights(from.d.solid);
    let one_way = from.d.one_way;
    cx.ed.edit(&format!("Form of {}", to.name), |p| {
        put(p, to, "solid", said(l, r))?;
        put(p, to, "one_way", json!(one_way))
    });
}
pub fn ui(ui: &mut Ui, cx: &mut Cx, s: &Set, t: &One, art: Option<&Art>) {
    let (all, _) = ui.allocate_exact_size(vec2(ui.available_width(), SIDE), Sense::hover());
    let field = Rect::from_min_size(all.min, vec2(SIDE, SIDE));
    let g = ui.painter_at(field);
    g.rect_filled(field, 5.0, theme::WELL);
    let size = s.rect([0, 0, 1, 1]).size();
    let k = (SIDE - 22.0) / size.max_elem();
    let r = Rect::from_center_size(field.center(), size * k);
    if let Some(a) = art {
        let from = s.rect([t.d.at[0], t.d.at[1], 1, 1]);
        let at = |p: Pos2| pos2(p.x / a.size.x, p.y / a.size.y);
        g.image(a.tex.id(), r, Rect::from_min_max(at(from.min), at(from.max)), Color32::WHITE);
    }
    draw(&g, s, &t.d, r, true);
    if s.grid.is_square() {
        grips(ui, cx, s, t, r);
    }
    let right = all.with_min_x(field.right() + 10.0);
    ui.scope_builder(UiBuilder::new().max_rect(right), |ui| buttons(ui, cx, s, t));
}
/// Ein Griff links und einer rechts: So hoch steht dort der Boden
fn grips(ui: &mut Ui, cx: &mut Cx, s: &Set, t: &One, r: Rect) {
    let ((mid, k), half) = (cell(s, r), s.grid.cell * 0.5);
    let now = heights(t.d.solid);
    for i in [0, 1] {
        let x = mid.x + [-half.x, half.x][i] * k;
        let y = |h: f32| mid.y + (half.y - h * s.grid.cell.y) * k;
        let q = pos2(x, y(now[i]));
        let hit = Rect::from_center_size(q, vec2(18.0, 18.0));
        let resp = ui.interact(hit, ui.scope_id().with(("height", i)), Sense::drag());
        resp.named(egui::Role::GraphicsSymbol, ["Height on the left", "Height on the right"][i])
            .holds(&now[i].to_string());
        let ink = if resp.hovered() || resp.dragged() { theme::BRIGHT } else { theme::ACCENT };
        ui.painter().circle(q, 5.0, ink, Stroke::new(1.5, theme::WELL));
        if let Some(m) = resp.interact_pointer_pos().filter(|_| resp.dragged()) {
            let h = ((y(0.0) - m.y) / (s.grid.cell.y * k)).clamp(0.0, 1.0);
            // Auf ganze Punkte, mit Alt frei
            let free = ui.input(|i| i.modifiers.alt);
            let h = if free { h } else { (h * s.grid.cell.y).round() / s.grid.cell.y };
            let mut new = now;
            new[i] = h;
            if new != now {
                let v = said(new[0], new[1]);
                cx.ed.step(ui.ctx(), "Height of the floor", |p| put(p, t, "solid", v));
            }
        }
        resp.on_hover_text("Height of the floor on this side. Alt: between the points of the picture");
    }
}
fn buttons(ui: &mut Ui, cx: &mut Cx, s: &Set, t: &One) {
    let now = t.d.solid;
    let mut new = None;
    ui.label(RichText::new("Solid").size(11.5).color(theme::WEAK));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let mut all = vec![
            (Shape::None, theme::icon(icons::PROHIBIT), "Nothing stops at this tile"),
            (Shape::Full, theme::icon(icons::SQUARE), "The whole tile is solid"),
        ];
        // Schrägen gibt es nur auf dem quadratischen Raster
        if s.grid.is_square() {
            let sign = |t: &str| RichText::new(t).size(16.0).strong();
            all.push((Shape::Slope(0.0, 1.0), sign("/"), "A slope up to the right"));
            all.push((Shape::Slope(1.0, 0.0), sign("\\"), "A slope down to the right"));
        }
        for (shape, icon, tip) in all {
            if widgets::tool(ui, true, now == shape, icon, tip, 30.0).clicked() {
                new = Some(heights(shape));
            }
        }
    });
    if let Some([l, r]) = new {
        cx.ed.edit(&format!("Form of {}", t.name), |p| put(p, t, "solid", said(l, r)));
    }
    ui.add_space(2.0);
    let mut one_way = t.d.one_way;
    let c = ui.add_enabled(now != Shape::None, egui::Checkbox::new(&mut one_way, "Only from above"));
    if c.on_hover_text("One can jump through it from below, and stands on it").changed() {
        cx.ed.edit("Only from above", |p| put(p, t, "one_way", json!(one_way)));
    }
    let copy = &mut cx.ed.flat.sets.copy;
    ui.toggle_value(copy, format!("{}  Click others", icons::PAINT_BRUSH))
        .on_hover_text("While this is on, a click on another tile in the picture gives it this form");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_form_is_written_the_short_way() {
        let read = |v: &Value| serde_json::from_value::<Shape>(v.clone()).unwrap();
        for (l, r, v) in [
            (0.0, 0.0, json!(false)),
            (1.0, 1.0, json!(true)),
            (0.0, 1.0, json!("/")),
            (1.0, 0.0, json!("\\")),
            (0.25, 0.5, json!([0.25, 0.5])),
        ] {
            assert_eq!(said(l, r), v);
            assert_eq!(heights(read(&v)), [l, r]);
        }
    }
}
