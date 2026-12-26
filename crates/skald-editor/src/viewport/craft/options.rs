use super::{blocks, brush, land, tiles};
use crate::{
    asset::AssetKind,
    drag,
    editor::Cx,
    theme::{self, icons, widgets},
    viewport::Tool,
};
use egui::{Frame, Margin, Rect, RichText, ScrollArea, Slider, Stroke, Ui, UiBuilder, vec2};
use skald_props::forms;
use std::collections::BTreeSet;

const WIDTH: f32 = 236.0;

pub fn ui(ui: &mut Ui, cx: &mut Cx, r: Rect) {
    let f: fn(&mut Ui, &mut Cx) = match cx.ed.look.tool {
        Tool::Brush => brush_ui,
        Tool::Block => block_ui,
        Tool::Land => |ui, cx| {
            title(ui, icons::MOUNTAINS, "Landscape");
            land::options(ui, cx);
        },
        Tool::Tiles => |ui, cx| {
            title(ui, icons::GRID_FOUR, "Tiles");
            tiles::options(ui, cx);
        },
        _ => return,
    };
    let at = Rect::from_min_size(
        r.min + vec2(if r.height() < 390.0 { 82.0 } else { 52.0 }, 46.0),
        vec2(WIDTH, (r.height() - 60.0).max(60.0)),
    );
    ui.scope_builder(UiBuilder::new().max_rect(at), |ui| {
        let look = Frame::new().fill(theme::PANEL.gamma_multiply(0.95)).stroke(Stroke::new(1.0, theme::LINE));
        let r = look.corner_radius(8).inner_margin(Margin::same(10)).show(ui, |ui| {
            ui.set_width(WIDTH - 20.0);
            f(ui, cx);
        });
        cx.ed.look.over.push(r.response.rect);
    });
}
fn title(ui: &mut Ui, icon: &str, text: &str) {
    ui.label(theme::strong(format!("{icon}  {text}")).size(13.5).color(theme::BRIGHT));
    ui.add_space(4.0);
}
fn brush_ui(ui: &mut Ui, cx: &mut Cx) {
    title(ui, icons::PAINT_BRUSH_BROAD, "Brush");
    models(ui, cx);
    fit(cx);
    let s = &mut cx.ed.look.craft.brush;
    ui.spacing_mut().slider_width = 92.0;
    ui.horizontal(|ui| {
        ui.selectable_value(&mut s.erase, false, "Paint");
        ui.selectable_value(&mut s.erase, true, "Erase");
    });
    ui.add_space(4.0);
    ui.add(Slider::new(&mut s.radius, 0.1..=60.0).logarithmic(true).text("Radius").suffix(" m").max_decimals(2));
    let gap = Slider::new(&mut s.gap, 0.05..=20.0).logarithmic(true).text("Distance").suffix(" m").max_decimals(2);
    ui.add(gap).on_hover_text("Two things never stand closer to each other than this");
    ui.add(Slider::new(&mut s.size[0], 0.1..=4.0).logarithmic(true).text("Smallest").suffix("×").max_decimals(2));
    ui.add(Slider::new(&mut s.size[1], 0.1..=4.0).logarithmic(true).text("Largest").suffix("×").max_decimals(2));
    ui.add(Slider::new(&mut s.lean, 0.0..=1.0).text("Lean").max_decimals(2))
        .on_hover_text("0 stands upright, 1 leans with the slope");
    ui.add(Slider::new(&mut s.tilt, 0.0..=45.0).text("Tilt").suffix("°").max_decimals(0))
        .on_hover_text("Tilted at random by up to this angle");
    ui.add(Slider::new(&mut s.sink, -0.5..=1.0).text("Sink").suffix(" m").max_decimals(2))
        .on_hover_text("How deep it is stuck in the ground");
    ui.add(Slider::new(&mut s.slope, 5.0..=180.0).text("Steepest").suffix("°").max_decimals(0))
        .on_hover_text("Nothing is set on steeper surfaces. 180° also paints ceilings");
    ui.checkbox(&mut s.solid, "Characters bump into it");
}
fn models(ui: &mut Ui, cx: &mut Cx) {
    let all = cx.ed.look.craft.brush.models.clone();
    let area = Frame::new().fill(theme::WELL).corner_radius(6).inner_margin(Margin::same(6)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        if all.is_empty() {
            ui.label(RichText::new("Drag models here from the files").size(12.0).color(theme::FAINT));
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
            for m in &all {
                let b = ui.button(RichText::new(format!("{m}  {}", icons::X)).size(12.0));
                if b.on_hover_text("Take it out of the brush").clicked() {
                    cx.ed.look.craft.brush.models.retain(|x| x != m);
                }
            }
        });
    });
    if let Some(a) = drag::asset(ui.ctx())
        && a.kind == AssetKind::Model
        && ui.rect_contains_pointer(area.response.rect)
    {
        ui.painter().rect_stroke(area.response.rect, 6.0, Stroke::new(1.5, theme::ACCENT), egui::StrokeKind::Inside);
        if ui.input(|i| i.pointer.any_released()) {
            add(&mut cx.ed.look.craft.brush, a.name.clone());
            drag::done(ui.ctx());
        }
    }
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.menu_button(format!("{}  Add", icons::PLUS), |ui| {
            let id = ui.unique_id();
            let mut find: String = ui.data(|d| d.get_temp(id)).unwrap_or_default();
            widgets::search(ui, &mut find, "Search the models");
            ui.data_mut(|d| d.insert_temp(id, find.clone()));
            let names: Vec<String> = cx.ed.library.names(AssetKind::Model).map(String::from).collect();
            ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                ui.set_min_width(200.0);
                for n in names.iter().filter(|n| n.contains(find.trim())).take(300) {
                    if ui.selectable_label(all.contains(n), n).clicked() {
                        add(&mut cx.ed.look.craft.brush, n.clone());
                    }
                }
            });
        });
        let some = !cx.ed.select.is_empty();
        if ui.add_enabled(some, egui::Button::new("From the selection")).clicked() {
            take(cx);
        }
    });
    ui.add_space(6.0);
}
fn fit(cx: &mut Cx) {
    let s = &cx.ed.look.craft.brush;
    let Some(l) = cx.live.as_ref().filter(|_| s.fit != s.models && !s.models.is_empty()) else { return };
    let there = |m: &&String| cx.ed.library.has(AssetKind::Model, m) && !l.a.models.contains_key(*m);
    let new: BTreeSet<String> = s.models.iter().filter(there).cloned().collect();
    if !new.is_empty() {
        return cx.ed.fetch(l.a, new);
    }
    let wide = |m: &String| l.a.models.get(m).map_or(0.8, |m| (m.max.x - m.min.x).max(m.max.z - m.min.z));
    let mean = s.models.iter().map(wide).sum::<f32>() / s.models.len() as f32;
    let s = &mut cx.ed.look.craft.brush;
    s.gap = ((mean * 11.0).round() / 10.0).clamp(0.05, 20.0);
    s.radius = s.radius.max(s.gap * 1.5);
    s.fit = s.models.clone();
}
fn add(s: &mut brush::Set, n: String) {
    if !s.models.contains(&n) {
        s.models.push(n);
    }
}
pub fn take(cx: &mut Cx) {
    for i in cx.ed.select.items().to_vec() {
        if let Some(m) = cx.ed.docs.p.value(i, "model").and_then(|m| m.as_str().map(String::from)) {
            add(&mut cx.ed.look.craft.brush, m);
        }
    }
}
fn icon(form: &str) -> &'static str {
    match form {
        "block_ramp" => icons::TRIANGLE,
        "block_stairs" => icons::STAIRS,
        "block_cylinder" => icons::CYLINDER,
        "block_sphere" => icons::SPHERE,
        "block_cone" => icons::TRAFFIC_CONE,
        "block_door" => icons::DOOR_OPEN,
        "block_window" => icons::FRAME_CORNERS,
        "block_arch" => icons::BRIDGE,
        _ => icons::CUBE,
    }
}
fn block_ui(ui: &mut Ui, cx: &mut Cx) {
    title(ui, icons::WALL, "Build blocks");
    let s: &mut blocks::Set = &mut cx.ed.look.craft.block;
    for f in forms::FORMS {
        let on = s.form == f.model;
        let b =
            egui::Button::selectable(on, format!("{}   {}", icon(f.model), f.title)).min_size(vec2(WIDTH - 20.0, 24.0));
        if ui.add(b).clicked() {
            s.form = f.model.into();
        }
    }
    ui.add_space(4.0);
    ui.checkbox(&mut s.solid, "Characters bump into it");
    ui.add_space(2.0);
    let t = "Drag the floor plan, let go, move for the height, click. Replace the blocks with real models later: \
             drag a model onto the field \"Model\" of the inspector.";
    ui.label(RichText::new(t).size(11.5).color(theme::WEAK));
}
