//! Links über dem Bild: Art des Strichs, die Karte, ihre Kacheln und die Ebenen der Szene.
use super::{
    Mode, WIDEST,
    board::{self, Board, board},
    grid::EMPTY,
    layers,
};
use crate::named::Named;
use crate::{
    editor::Cx,
    theme::{self, icons, widgets},
    viewport::short,
};
use egui::{
    Align2, Color32, ColorImage, ComboBox, DragValue, FontId, Id, Rect, RichText, ScrollArea, Sense, Stroke,
    StrokeKind, TextureHandle, TextureOptions, Ui, pos2, vec2,
};
use skald_core::scene::flat2d::tiles::TileSet;
use skald_edit::{Info, json};
use std::sync::{Arc, Weak};

const MODES: [(Mode, &str, &str); 4] = [
    (Mode::Pen, icons::PENCIL_LINE, "With a brush"),
    (Mode::Line, icons::LINE_SEGMENT, "A straight line"),
    (Mode::Area, icons::SELECTION, "A rectangle"),
    (Mode::Fill, icons::PAINT_BUCKET, "Fill what is connected"),
];
/// Kantenlänge eines Feldes in der Auswahl
const FIELD: f32 = 34.0;
/// So viele Kacheln stehen im gemeinsamen Bild nebeneinander
const ROW: usize = 8;

pub fn ui(ui: &mut Ui, cx: &mut Cx) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        for (m, icon, tip) in MODES {
            let on = cx.ed.look.craft.tiles.mode == m;
            if widgets::tool(ui, true, on, theme::icon(icon), tip, 30.0).clicked() {
                cx.ed.look.craft.tiles.mode = m;
            }
        }
        tip(ui, cx);
    });
    ui.add_space(4.0);
    maps(ui, cx);
    match board(cx) {
        Ok(b) => palette(ui, cx, &b),
        Err(e) => {
            ui.label(RichText::new(format!("{e:#}")).size(12.0).color(theme::WEAK));
        }
    }
    layers::ui(ui, cx);
}
/// Daneben: Breite des Pinsels, oder das Stück, mit dem gemalt wird
fn tip(ui: &mut Ui, cx: &mut Cx) {
    let s = &mut cx.ed.look.craft.tiles;
    if let Some(size) = s.stamp.as_ref().map(|i| i.size) {
        let t = format!("{}  {} × {}", icons::STAMP, size[0], size[1]);
        let b = ui.button(RichText::new(t).size(12.0).color(theme::LINK));
        if b.on_hover_text("Painting with a piece of the map. Click to go back to single tiles").clicked() {
            s.stamp = None;
        }
        return;
    }
    if !matches!(s.mode, Mode::Pen | Mode::Line) {
        return;
    }
    ui.add_space(6.0);
    s.wide = s.wide();
    let unit = if s.wide == 1 { " tile" } else { " tiles" };
    let d = DragValue::new(&mut s.wide).range(1..=WIDEST).speed(0.05).suffix(unit);
    ui.add(d).on_hover_text("Width of the brush, Ctrl + wheel in the picture");
}
fn name(cx: &Cx, i: &Info) -> String {
    let l = board::layer_of(cx, i.id);
    if i.name.is_empty() { format!("on {l}") } else { format!("{}, on {l}", i.name) }
}
/// Welche Karte, und eine neue
fn maps(ui: &mut Ui, cx: &mut Cx) {
    let all = board::all(cx, "map");
    let now = board::map(cx);
    ui.horizontal(|ui| {
        let shown = all.iter().find(|i| Some(i.id) == now).map_or("No map yet".into(), |i| name(cx, i));
        let b = ComboBox::from_id_salt("tile_map").width(ui.available_width() - 40.0).selected_text(shown);
        let list = b.icon(widgets::caret).show_ui(ui, |ui| {
            for i in &all {
                if ui.selectable_label(Some(i.id) == now, name(cx, i)).clicked() {
                    cx.ed.look.craft.tiles.map = Some(i.id);
                    cx.ed.select.only(i.id);
                }
            }
        });
        list.response.named(egui::Role::ComboBox, "Tile map");
        let menu = ui.menu_button(icons::PLUS, |ui| {
            let sets = crate::data::tile_sets(&cx.ed.docs.p);
            if sets.is_empty() {
                ui.label("There is no file in tiles/ yet, see: skald docs 2d");
            }
            for s in sets {
                if ui.button(format!("New map with the tiles of {s}")).clicked() {
                    new(cx, &s);
                    ui.close();
                }
            }
        });
        crate::named::Named::named(&menu.response, egui::Role::Button, "New map");
        menu.response.on_hover_text("New map");
    });
    ui.add_space(4.0);
}
/// Neue Karte auf der Ebene der jetzigen, mit einer Kachel dort, wohin man sieht
fn new(cx: &mut Cx, set: &str) {
    let live = cx.live.as_ref().and_then(|l| {
        let w = l.game.world.borrow();
        let p = w.flat.as_ref()?;
        let t = p.shelf.tiles(set).ok()?.set.clone();
        Some((t.tiles.iter().find_map(|t| t.key)?, t.grid.cell / t.texels.unwrap_or(p.desc.canvas.texels)))
    });
    let Some((sign, tile)) = live else {
        cx.ed.toasts.add(crate::toast::Tone::Bad, format!("tiles/{set}.toml cannot be read, or no tile has a key"));
        return;
    };
    let now = board::map(cx);
    let file = now.and_then(|i| cx.ed.docs.p.info(i)).map_or_else(|| cx.ed.docs.main(), |i| i.file);
    let layer = now.map(|i| board::layer_of(cx, i)).filter(|l| l != "main");
    let at = cx.ed.look.cam.pos.truncate();
    let on = |v: f32, tile: f32| ((v / tile).floor() * tile * 1e4).round() as f64 / 1e4;
    let name = cx.ed.docs.p.free_name(&file, "map");
    let mut v = json!({ "name": name, "tiles": set });
    if let Some(l) = layer {
        v["layer"] = l.into();
    }
    v["pos"] = json!([on(at.x, tile.x), on(at.y, tile.y)]);
    v["rows"] = format!("{sign}\n").into();
    if let Some(id) = cx.ed.edit("New map", |p| p.add_table(&file, "map", true, v)) {
        cx.ed.look.craft.tiles.map = Some(id);
        cx.ed.select.only(id);
    }
}
fn palette(ui: &mut Ui, cx: &mut Cx, b: &Board) {
    let set = &b.laid.set;
    let art = sheet(ui, set);
    let s = &cx.ed.look.craft.tiles;
    let now = s.sign.filter(|c| s.stamp.is_none() && b.knows(*c)).or_else(|| b.first().filter(|_| s.stamp.is_none()));
    let mut chosen = None;
    ScrollArea::vertical().id_salt("tiles").max_height(FIELD * 6.0).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
            let mut field = |ui: &mut Ui, sign: char, tip: String, draw: &dyn Fn(&Ui, Rect)| {
                let (r, a) = ui.allocate_exact_size(vec2(FIELD, FIELD), Sense::click());
                a.named(egui::Role::Cell, &tip).on(now == Some(sign));
                ui.painter().rect_filled(r, 4.0, theme::WELL);
                draw(ui, r.shrink(3.0));
                let edge = match (now == Some(sign), a.hovered()) {
                    (true, _) => Stroke::new(2.0, theme::ACCENT),
                    (_, true) => Stroke::new(1.0, theme::BRIGHT),
                    _ => Stroke::new(1.0, theme::LINE),
                };
                ui.painter().rect_stroke(r, 4.0, edge, StrokeKind::Inside);
                if a.on_hover_text(tip).clicked() {
                    chosen = Some(sign);
                }
            };
            let sign = |ui: &Ui, r: Rect, t: &str| {
                let p = ui.painter();
                p.text(r.center(), Align2::CENTER_CENTER, t, FontId::proportional(17.0), theme::TEXT);
            };
            field(ui, EMPTY, "Nothing: erases".into(), &|ui, r| sign(ui, r, icons::ERASER));
            for (i, t) in set.tiles.iter().enumerate() {
                let Some(key) = t.key else { continue };
                let from = [(i % ROW) as f32, (i / ROW) as f32];
                let size = [ROW as f32, set.tiles.len().div_ceil(ROW) as f32];
                let uv =
                    Rect::from_min_size(pos2(from[0] / size[0], from[1] / size[1]), vec2(1.0 / size[0], 1.0 / size[1]));
                let tip = format!("{}, written as {key}", t.name);
                field(ui, key, tip, &|ui, r| {
                    // Hohe Bilder bleiben schmal
                    let k = vec2(set.size[0] as f32, set.size[1] as f32) / set.size[0].max(set.size[1]) as f32;
                    let r = Rect::from_center_size(r.center(), r.size() * k);
                    ui.painter().image(art.id(), r, uv, Color32::WHITE);
                });
            }
            for (k, prefab) in &b.things {
                let Some(key) = k.chars().next() else { continue };
                field(ui, key, format!("Prefab {prefab}, written as {key}"), &|ui, r| sign(ui, r, k));
            }
        });
    });
    if let Some(s) = chosen {
        let t = &mut cx.ed.look.craft.tiles;
        (t.sign, t.stamp) = (Some(s), None);
    }
    let ([w, h], m) = (b.field.size, b.field.extent());
    let (wide, high) = (short(m.x), short(m.y));
    let t = format!("{w} × {h} tiles, {wide} × {high} m. Painting beyond the edge makes it larger.");
    ui.label(RichText::new(t).size(11.5).color(theme::WEAK));
}
/// Von jeder Kachel ein Bild, alle in einem
fn sheet(ui: &Ui, set: &Arc<TileSet>) -> TextureHandle {
    // Die schwache Zeigerhälfte hält den Platz frei: Kein neuer Satz liegt dort, wo dieser lag
    let (id, key) = (Id::unique("tile_sheet"), Arc::downgrade(set));
    if let Some((k, t)) = ui.data(|d| d.get_temp::<(Weak<TileSet>, TextureHandle)>(id))
        && k.ptr_eq(&key)
    {
        return t;
    }
    let how = if set.size[0] <= 32 { TextureOptions::NEAREST } else { TextureOptions::LINEAR };
    let t = ui.ctx().load_texture("tiles", picture(set), how);
    ui.data_mut(|d| d.insert_temp(id, (key, t.clone())));
    t
}
fn picture(set: &TileSet) -> ColorImage {
    let ([s, high], all) = (set.size.map(|s| s as usize), &set.atlas.color);
    let mut out = ColorImage::filled([s * ROW, high * set.tiles.len().div_ceil(ROW).max(1)], Color32::TRANSPARENT);
    for (i, t) in set.tiles.iter().enumerate() {
        let [x, y, w, h] = set.atlas.cells[t.cell(0, 0, 0, 0.0) as usize].map(|v| v as usize);
        for (u, v) in (0..h.min(high)).flat_map(|v| (0..w.min(s)).map(move |u| (u, v))) {
            let k = ((y + v) * all.w as usize + x + u) * 4;
            let c = Color32::from_rgba_unmultiplied(all.px[k], all.px[k + 1], all.px[k + 2], all.px[k + 3]);
            out[(i % ROW * s + u, i / ROW * high + v)] = c;
        }
    }
    out
}
