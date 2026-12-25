//! Werkzeuge über dem Bild: links Auswählen, Bewegen, Raster, rechts Kamera, Ansicht und Anzeige.
use super::{Pivot, Shade, Side, Space, Tool};
use crate::{
    action,
    editor::Cx,
    named::Named,
    theme::{self, icons, widgets},
};
use egui::{Align, Frame, Layout, Margin, Rect, RichText, Slider, Stroke, Ui, UiBuilder, vec2};

const NARROW: f32 = 760.0;
const HIGH: f32 = 28.0;
const MAIN: &[Tool] = &[Tool::Hand, Tool::Select, Tool::Move, Tool::Rotate, Tool::Scale, Tool::Rect, Tool::All];

pub fn ui(ui: &mut Ui, cx: &mut Cx, r: Rect) {
    let row = Rect::from_min_size(r.min + vec2(8.0, 8.0), vec2(r.width() - 16.0, 30.0));
    let narrow = r.width() < NARROW;
    cx.ed.look.over.clear();
    rail(ui, cx, r);
    let build = |l| UiBuilder::new().max_rect(row).layout(l);
    ui.scope_builder(build(Layout::left_to_right(Align::Center)), |ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        plate(ui, cx, |ui, cx| {
            axes(ui, cx, narrow);
            snapping(ui, cx, narrow);
        });
    });
    ui.scope_builder(build(Layout::right_to_left(Align::Center)), |ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        plate(ui, cx, |ui, cx| show(ui, cx, narrow));
        if !cx.ed.look.flat {
            plate(ui, cx, |ui, cx| shading(ui, cx, narrow));
            plate(ui, cx, |ui, cx| camera(ui, cx, narrow));
        }
    });
}
fn rail(ui: &mut Ui, cx: &mut Cx, r: Rect) {
    let (l, land) = (&cx.ed.look, cx.ed.docs.beside("land").is_some());
    let craft = if l.flat { &[Tool::Tiles][..] } else { &[Tool::Brush, Tool::Block][..] };
    let more = craft.iter().chain(land.then_some(&Tool::Land)).chain([&Tool::Measure]);
    let all: Vec<Tool> = MAIN.iter().chain(more).copied().collect();
    let rows = (((r.height() - 58.0) / HIGH) as usize).max(4);
    let columns = all.len().div_ceil(rows);
    let size = vec2(columns as f32 * 30.0 + 6.0, all.len().min(rows) as f32 * HIGH + 6.0);
    let at = Rect::from_min_size(r.min + vec2(8.0, 46.0), size);
    cx.ed.look.over.push(at);
    let line = Stroke::new(1.0, theme::LINE);
    ui.painter().rect(at, 6.0, theme::PANEL.gamma_multiply(0.92), line, egui::StrokeKind::Inside);
    for (nr, tool) in all.into_iter().enumerate() {
        let to = at.min + vec2(3.0 + (nr / rows) as f32 * 30.0, 3.0 + (nr % rows) as f32 * HIGH);
        let cell = UiBuilder::new().max_rect(Rect::from_min_size(to, vec2(30.0, HIGH)));
        ui.scope_builder(cell, |ui| {
            let (id, icon) = face(tool);
            button(ui, cx, id, cx.ed.look.tool == tool, icon);
        });
    }
}
fn face(t: Tool) -> (&'static str, &'static str) {
    match t {
        Tool::Hand => ("tool.hand", icons::HAND),
        Tool::Select => ("tool.select", icons::CURSOR),
        Tool::Move => ("tool.move", icons::ARROWS_OUT_CARDINAL),
        Tool::Rotate => ("tool.rotate", icons::ARROWS_CLOCKWISE),
        Tool::Scale => ("tool.scale", icons::RESIZE),
        Tool::Rect => ("tool.rect", icons::BOUNDING_BOX),
        Tool::All => ("tool.all", icons::GPS),
        Tool::Measure => ("tool.measure", icons::RULER),
        Tool::Brush => ("tool.brush", icons::PAINT_BRUSH_BROAD),
        Tool::Block => ("tool.block", icons::WALL),
        Tool::Land => ("tool.land", icons::MOUNTAINS),
        Tool::Tiles => ("tool.tiles", icons::GRID_FOUR),
    }
}
/// Dunkle, leicht durchsichtige Unterlage
fn plate(ui: &mut Ui, cx: &mut Cx, f: impl FnOnce(&mut Ui, &mut Cx)) {
    let fill = theme::PANEL.gamma_multiply(0.92);
    let look = Frame::new().fill(fill).stroke(Stroke::new(1.0, theme::LINE)).corner_radius(6);
    let r = look.inner_margin(Margin::symmetric(3, 1)).show(ui, |ui| {
        ui.set_height(26.0);
        ui.spacing_mut().item_spacing.x = 1.0;
        let w = &mut ui.visuals_mut().widgets;
        w.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
        w.inactive.bg_stroke = Stroke::NONE;
        w.hovered.bg_stroke = Stroke::NONE;
        w.open.bg_stroke = Stroke::NONE;
        ui.horizontal_centered(|ui| f(ui, cx));
    });
    cx.ed.look.over.push(r.response.rect);
}
fn button(ui: &mut Ui, cx: &mut Cx, id: &str, down: bool, icon: &str) {
    let Some(a) = action::find(id) else { return };
    let tip = format!("{}  ({})", a.title, cx.ed.keys.text(a));
    if widgets::tool(ui, true, down, theme::icon(icon), &tip, 30.0).clicked() {
        cx.ed.run(a.id);
    }
}
fn axes(ui: &mut Ui, cx: &mut Cx, narrow: bool) {
    let (local, centre) = (cx.ed.look.space == Space::Local, cx.ed.look.pivot == Pivot::Centre);
    let pivot = if centre { (icons::CROSSHAIR_SIMPLE, "Centre") } else { (icons::PUSH_PIN, "Pivot") };
    let space = if local { (icons::CUBE, "Local") } else { (icons::GLOBE, "World") };
    for (id, (icon, name)) in [("tool.pivot", pivot), ("tool.space", space)] {
        let Some(a) = action::find(id) else { continue };
        let tip = format!("{}  ({})", a.title, cx.ed.keys.text(a));
        let b = ui.button(RichText::new(words(icon, name, narrow)).size(12.0));
        b.named(egui::Role::Button, name);
        if b.on_hover_text(tip).clicked() {
            cx.ed.run(id);
        }
    }
}
fn words(icon: &str, name: &str, narrow: bool) -> String {
    if narrow { icon.into() } else { format!("{icon}  {name}") }
}
fn snapping(ui: &mut Ui, cx: &mut Cx, narrow: bool) {
    button(ui, cx, "tool.snap", cx.ed.prefs.snap, icons::MAGNET);
    button(ui, cx, "tool.sides", cx.ed.prefs.snap_sides, icons::ALIGN_LEFT_SIMPLE);
    let p = &mut cx.ed.prefs;
    let list = |ui: &mut Ui, v: &mut f32, all: &[f32], unit: &str, tip: &str| {
        let text = RichText::new(format!("{v}{unit}")).size(12.0);
        ui.menu_button(text, |ui| {
            for x in all {
                if ui.selectable_label(v == x, format!("{x}{unit}")).clicked() {
                    *v = *x;
                    ui.close();
                }
            }
        })
        .response
        .on_hover_text(tip);
    };
    list(ui, &mut p.snap_move, &[0.01, 0.05, 0.1, 0.25, 0.5, 1.0, 2.0, 5.0], " m", "Step for moving");
    if narrow {
        return;
    }
    list(ui, &mut p.snap_turn, &[1.0, 5.0, 10.0, 15.0, 22.5, 45.0, 90.0], "°", "Step for rotating");
    list(ui, &mut p.snap_scale, &[0.01, 0.05, 0.1, 0.25, 0.5, 1.0], "×", "Step for scaling");
}
fn camera(ui: &mut Ui, cx: &mut Cx, narrow: bool) {
    let l = &mut cx.ed.look;
    let name = l.side.map_or("Perspective".into(), |s| format!("{s:?}"));
    let b = ui.menu_button(RichText::new(words(icons::VIDEO_CAMERA, &name, narrow)).size(12.0), |ui| {
        ui.set_min_width(250.0);
        if ui.selectable_label(l.side.is_none(), format!("{}  Perspective", icons::PERSPECTIVE)).clicked() {
            l.side = None;
        }
        ui.horizontal(|ui| {
            for s in Side::ALL {
                if ui.selectable_label(l.side == Some(s), format!("{s:?}")).clicked() {
                    l.side = Some(s);
                }
            }
        });
        ui.separator();
        ui.add(Slider::new(&mut l.cam.fov, 10.0..=110.0).text("Field of view").suffix("°").fixed_decimals(0));
        let speed = Slider::new(&mut cx.ed.prefs.fly_speed, 0.2..=400.0).logarithmic(true);
        ui.add(speed.text("Fly speed").suffix(" m/s").max_decimals(1));
        ui.checkbox(&mut cx.ed.prefs.invert_y, "Look upside down");
    });
    b.response.named(egui::Role::Button, &name);
}
fn shading(ui: &mut Ui, cx: &mut Cx, narrow: bool) {
    let l = &mut cx.ed.look;
    let now = Shade::ALL.iter().find(|s| s.debug == l.debug).unwrap_or(&Shade::ALL[0]);
    let b = ui.menu_button(RichText::new(words(now.icon, now.name, narrow)).size(12.0), |ui| {
        for s in Shade::ALL {
            if ui.selectable_label(s.debug == l.debug, format!("{}   {}", s.icon, s.name)).clicked() {
                l.debug = s.debug;
                ui.close();
            }
        }
    });
    b.response.named(egui::Role::Button, now.name);
}
fn show(ui: &mut Ui, cx: &mut Cx, narrow: bool) {
    let b = ui.menu_button(RichText::new(words(icons::EYE, "Show", narrow)).size(12.0), |ui| {
        let s = &mut cx.ed.look.show;
        ui.checkbox(&mut s.grid, "Grid");
        ui.checkbox(&mut s.icons, "Icons of lights, sounds and zones");
        ui.checkbox(&mut s.outline, "Outline of the selection");
        if cx.ed.look.flat {
            ui.checkbox(&mut s.solid, "Solid tiles and bodies");
        }
        ui.checkbox(&mut s.times, "Times of the graphics card");
        ui.checkbox(&mut cx.ed.prefs.realtime, "Moving wind, water and effects");
    });
    b.response.named(egui::Role::Button, "Show");
}
