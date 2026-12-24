//! Werkzeuge über dem Bild: links Auswählen, Bewegen, Raster, rechts Kamera, Ansicht und Anzeige.
use super::{Shade, Side, Space, Tool};
use crate::{
    action,
    editor::Cx,
    theme::{self, icons, widgets},
};
use egui::{Align, Frame, Layout, Margin, Rect, RichText, Slider, Stroke, Ui, UiBuilder, vec2};

pub fn ui(ui: &mut Ui, cx: &mut Cx, r: Rect) {
    let row = Rect::from_min_size(r.min + vec2(8.0, 8.0), vec2(r.width() - 16.0, 30.0));
    cx.ed.look.over.clear();
    let build = |l| UiBuilder::new().max_rect(row).layout(l);
    ui.scope_builder(build(Layout::left_to_right(Align::Center)), |ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        plate(ui, cx, tools);
        plate(ui, cx, snapping);
    });
    ui.scope_builder(build(Layout::right_to_left(Align::Center)), |ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        plate(ui, cx, show);
        // In 2D gibt es weder eine andere Seite noch Prüfbilder
        if !cx.ed.look.flat {
            plate(ui, cx, shading);
            plate(ui, cx, camera);
        }
    });
}
/// Dunkle, leicht durchsichtige Unterlage
fn plate(ui: &mut Ui, cx: &mut Cx, f: fn(&mut Ui, &mut Cx)) {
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
fn tools(ui: &mut Ui, cx: &mut Cx) {
    let t = cx.ed.look.tool;
    button(ui, cx, "tool.select", t == Tool::Select, icons::CURSOR);
    button(ui, cx, "tool.move", t == Tool::Move, icons::ARROWS_OUT_CARDINAL);
    button(ui, cx, "tool.rotate", t == Tool::Rotate, icons::ARROWS_CLOCKWISE);
    button(ui, cx, "tool.scale", t == Tool::Scale, icons::RESIZE);
    // Kacheln gibt es nur in 2D, Modelle nur in 3D
    if cx.ed.look.flat {
        button(ui, cx, "tool.tiles", t == Tool::Tiles, icons::GRID_FOUR);
    } else {
        button(ui, cx, "tool.brush", t == Tool::Brush, icons::PAINT_BRUSH_BROAD);
        button(ui, cx, "tool.block", t == Tool::Block, icons::WALL);
    }
    if cx.ed.docs.beside("land").is_some() {
        button(ui, cx, "tool.land", t == Tool::Land, icons::MOUNTAINS);
    }
    button(ui, cx, "tool.measure", t == Tool::Measure, icons::RULER);
    let local = cx.ed.look.space == Space::Local;
    button(ui, cx, "tool.space", false, if local { icons::CUBE } else { icons::GLOBE });
}
fn snapping(ui: &mut Ui, cx: &mut Cx) {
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
    list(ui, &mut p.snap_turn, &[1.0, 5.0, 10.0, 15.0, 22.5, 45.0, 90.0], "°", "Step for rotating");
    list(ui, &mut p.snap_scale, &[0.01, 0.05, 0.1, 0.25, 0.5, 1.0], "×", "Step for scaling");
}
fn camera(ui: &mut Ui, cx: &mut Cx) {
    let l = &mut cx.ed.look;
    let name = l.side.map_or("Perspective".into(), |s| format!("{s:?}"));
    ui.menu_button(RichText::new(format!("{}  {name}", icons::VIDEO_CAMERA)).size(12.0), |ui| {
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
}
fn shading(ui: &mut Ui, cx: &mut Cx) {
    let l = &mut cx.ed.look;
    let now = Shade::ALL.iter().find(|s| s.debug == l.debug).unwrap_or(&Shade::ALL[0]);
    ui.menu_button(RichText::new(format!("{}  {}", now.icon, now.name)).size(12.0), |ui| {
        for s in Shade::ALL {
            if ui.selectable_label(s.debug == l.debug, format!("{}   {}", s.icon, s.name)).clicked() {
                l.debug = s.debug;
                ui.close();
            }
        }
    });
}
fn show(ui: &mut Ui, cx: &mut Cx) {
    ui.menu_button(RichText::new(format!("{}  Show", icons::EYE)).size(12.0), |ui| {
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
}
