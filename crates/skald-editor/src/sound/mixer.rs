//! Das Mischpult: ein Streifen je Kanal mit Regler und Pegel. Ein Klick zeigt rechts, was der Kanal noch tut.
use super::{files, find, list, quoted, set, within};
use crate::named::Named;
use crate::{
    editor::Cx,
    graph::sheet::file_name,
    theme::{self, icons, widgets},
    toast::Tone,
};
use egui::{
    Align2, Color32, FontId, Rect, ScrollArea, Sense, Slider, SliderClamping, Stroke, Ui, UiBuilder, pos2, vec2,
};
use serde_json::json;
use skald_edit::Project;

mod channel;

/// Immer da
const BUILT_IN: &[&str] = &["master", "space", "effects", "ambience", "voice", "music", "interface"];
const LOW: f32 = -40.0;
const HIGH: f32 = 12.0;

pub fn create(cx: &mut Cx, name: &str) {
    let Some(name) = file_name(name) else { return };
    let files = files(cx);
    if BUILT_IN.contains(&&name[..]) || find(&cx.ed.docs.p, &files, "bus", &name).is_some() {
        return cx.ed.toasts.add(Tone::Bad, format!("There is a channel {name} already"));
    }
    cx.ed.edit(&format!("New channel {name}"), |p| set(p, &files, "bus", &name, "parent", json!("effects")));
    (cx.ed.sound.tab, cx.ed.sound.bus) = (super::Tab::Mixer, name);
    cx.ed.show.push("sound".into());
}
/// Eingebaute zuerst, dann die eigenen, wie sie in den Dateien stehen
fn names(p: &Project, files: &[String]) -> Vec<String> {
    let mut v: Vec<String> = BUILT_IN.iter().map(|b| b.to_string()).collect();
    for i in files.iter().flat_map(|f| p.list(f)).filter(|i| i.key == "bus") {
        for (n, _) in p.values(i.id).and_then(|v| v.as_object()).into_iter().flatten() {
            if !v.contains(n) {
                v.push(n.clone());
            }
        }
    }
    v
}
pub fn ui(ui: &mut Ui, cx: &mut Cx) {
    let files = files(cx);
    let all = names(&cx.ed.docs.p, &files);
    let open = all.contains(&cx.ed.sound.bus);
    let whole = ui.available_rect_before_wrap();
    let (left, right) = if open { list(ui, 0.34) } else { (whole, whole) };
    within(ui, left, |ui| {
        ScrollArea::horizontal().auto_shrink(false).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                ui.add_space(6.0);
                all.iter().for_each(|n| strip(ui, cx, &files, n, left.height() - 10.0));
            });
        });
    });
    if open {
        within(ui, right, |ui| {
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| channel::ui(ui, cx, &files, &all));
        });
    }
}
fn strip(ui: &mut Ui, cx: &mut Cx, files: &[String], n: &str, high: f32) {
    let on = cx.ed.sound.bus == n;
    let (r, back) = ui.allocate_exact_size(vec2(78.0, high), Sense::click());
    back.named(egui::Role::Cell, n).on(on);
    ui.painter().rect_filled(r, 4.0, if on { theme::SELECT } else { theme::RAISED });
    if back.clicked() {
        cx.ed.sound.bus = if on { String::new() } else { n.into() };
    }
    let own = find(&cx.ed.docs.p, files, "bus", n);
    let v = own.and_then(|i| cx.ed.docs.p.get(i, &quoted(n))).unwrap_or_default();
    let ink = if BUILT_IN.contains(&n) { theme::TEXT } else { theme::BRIGHT };
    let t = widgets::cut(ui, n, 12.0, ink, 70.0);
    ui.painter().galley(pos2(r.center().x - t.size().x / 2.0, r.top() + 5.0), t, ink);
    let mut db = v["volume"].as_f64().unwrap_or(0.0) as f32;
    let slide = Rect::from_min_max(pos2(r.left() + 10.0, r.top() + 24.0), pos2(r.left() + 42.0, r.bottom() - 22.0));
    // Ein eigenes Kind: `scope_builder` rückte die Stelle für den nächsten Streifen auf den Regler zurück
    {
        let ui = &mut ui.new_child(UiBuilder::new().max_rect(slide).id_salt(n));
        ui.spacing_mut().slider_width = slide.height();
        let s = Slider::new(&mut db, LOW..=HIGH).vertical().show_value(false).step_by(0.5);
        // Erst beim Ziehen auf die Raste, sonst änderte schon das Ansehen einen Kanal mit −3,2
        let resp = ui.add(s.clamping(SliderClamping::Edits));
        resp.named(egui::Role::Slider, &format!("Volume of {n}"));
        let resp = resp.on_hover_text("Double click: as recorded");
        let zero = resp.double_clicked();
        if resp.changed() || zero {
            let v = if zero { json!(0) } else { crate::inspector::value::tidy(db as f64) };
            cx.ed.step(ui.ctx(), &format!("Volume of {n}"), |p| set(p, files, "bus", n, "volume", v));
        }
    }
    meter(ui, cx, n, slide.translate(vec2(38.0, 0.0)).with_max_x(r.right() - 12.0));
    let more = [("eq", icons::WAVE_SINE), ("compress", icons::ARROWS_IN_LINE_VERTICAL), ("duck", icons::ARROW_DOWN)];
    let used: String = more.iter().filter(|m| !v[m.0].is_null()).map(|m| m.1).collect();
    let (g, font) = (ui.painter(), FontId::proportional(11.5));
    let y = r.bottom() - 11.0;
    g.text(pos2(r.left() + 10.0, y), Align2::LEFT_CENTER, format!("{db:+.1}"), font.clone(), theme::WEAK);
    g.text(pos2(r.right() - 8.0, y), Align2::RIGHT_CENTER, used, font, theme::ACCENT_DIM);
}
/// Pegel jetzt, darüber die Spitze. Was ein Kompressor oder ein anderer Kanal wegnimmt, kommt von oben
fn meter(ui: &Ui, cx: &Cx, n: &str, r: Rect) {
    let g = ui.painter();
    g.rect_filled(r, 2.0, theme::WELL);
    let Some(b) = cx.ed.sound.now.as_ref().map(|v| &v["buses"][n]).filter(|b| b.is_object()) else { return };
    let v = |k: &str| b[k].as_f64().unwrap_or(-100.0) as f32;
    let y = |db: f32| r.bottom() - ((db + 60.0) / 66.0).clamp(0.0, 1.0) * r.height();
    let ink = |db: f32| if db > -1.0 { theme::BAD } else { theme::GOOD };
    let level = v("level");
    g.rect_filled(r.with_min_y(y(level)), 2.0, ink(level).gamma_multiply(0.8));
    g.hline(r.x_range(), y(v("peak")), Stroke::new(1.5, ink(v("peak"))));
    let less = v("compressed").abs().min(60.0) + v("ducked").abs().min(60.0);
    if less > 0.3 && less < 60.0 {
        let side = r.with_min_x(r.right() - 4.0);
        g.rect_filled(side.with_max_y(r.top() + less / 30.0 * r.height()), 1.0, Color32::from_rgb(230, 170, 60));
    }
}
