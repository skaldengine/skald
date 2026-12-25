//! Mischraum: Aufnahmen stehen als Punkte auf einer Fläche, die Zahlen der Figur sagen, zwischen welchen gemischt wird.
use super::{motion, read::State};
use crate::named::Named;
use crate::{
    editor::Cx,
    inspector::value::tidy,
    theme::{self, icons, widgets},
};
use egui::{Align2, DragValue, FontId, Pos2, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};
use serde_json::{Value, json};

fn number(v: &Value) -> f32 {
    v.as_f64().unwrap_or(0.0) as f32
}
/// `now`: wo die laufende Figur gerade ist
pub fn ui(ui: &mut Ui, cx: &mut Cx, s: &State, now: Option<[f32; 2]>) {
    let axes: Vec<&str> = s.v["blend"]["axes"].as_array().into_iter().flatten().filter_map(|a| a.as_str()).collect();
    let all: Vec<Value> = s.v["blend"]["motions"].as_array().cloned().unwrap_or_default();
    let flat = axes.len() == 2;
    let at = |v: &Value| [number(&v["at"][0]), if flat { number(&v["at"][1]) } else { 0.0 }];
    let id = ui.scope_id().with("blend");
    let mut pick: usize = ui.data(|d| d.get_temp(id)).unwrap_or(0);
    // Etwas Rand um alle Punkte
    let far = |i: usize| all.iter().map(|v| at(v)[i].abs()).fold(0.5f32, f32::max) * 1.25;
    let far = [far(0), far(1)];
    let side = ui.available_width().min(320.0);
    let (r, back) = ui.allocate_exact_size(vec2(side, if flat { side * 0.8 } else { 64.0 }), Sense::click());
    back.named(egui::Role::Canvas, "Blend");
    let g = ui.painter().with_clip_rect(r);
    g.rect(r, 5.0, theme::WELL, Stroke::new(1.0, theme::LINE), egui::StrokeKind::Inside);
    let inner = r.shrink(16.0);
    let k = vec2(inner.width() / 2.0 / far[0], inner.height() / 2.0 / far[1]);
    let to = |p: [f32; 2]| pos2(r.center().x + p[0] * k.x, r.center().y - p[1] * k.y);
    let thin = Stroke::new(1.0, theme::LINE);
    g.hline(r.x_range(), r.center().y, thin);
    if flat {
        g.vline(r.center().x, r.y_range(), thin);
    }
    let small = FontId::proportional(10.5);
    let name = |i: usize| axes.get(i).copied().unwrap_or("");
    g.text(r.right_center() - vec2(5.0, 9.0), Align2::RIGHT_CENTER, name(0), small.clone(), theme::FAINT);
    if flat {
        g.text(r.center_top() + vec2(5.0, 9.0), Align2::LEFT_CENTER, name(1), small.clone(), theme::FAINT);
    }
    for (i, v) in all.iter().enumerate() {
        let c = to(at(v));
        let hit = ui.interact(Rect::from_center_size(c, vec2(18.0, 18.0)), id.with(i), Sense::click_and_drag());
        hit.named(egui::Role::GraphicsSymbol, v["motion"].as_str().unwrap_or_default()).on(i == pick);
        if hit.clicked() || hit.drag_started() {
            pick = i;
        }
        if hit.dragged() {
            let m: Pos2 = c + hit.drag_delta();
            let new = [(m.x - r.center().x) / k.x, (r.center().y - m.y) / k.y];
            let new: Vec<Value> = new[..axes.len().clamp(1, 2)].iter().map(|x| tidy(*x as f64)).collect();
            let path = s.at(&format!("blend.motions.{i}.at"));
            cx.ed.step(ui.ctx(), "Move a recording", |p| p.set(s.thing, &path, json!(new)));
        }
        let on = i == pick;
        let ink = if on { theme::ACCENT } else { theme::LINK };
        g.circle(c, if on || hit.hovered() { 6.0 } else { 4.5 }, ink, Stroke::new(1.0, theme::BRIGHT));
        let n = v["motion"].as_str().unwrap_or_default();
        let n = n.rsplit('/').next().unwrap_or(n);
        g.text(
            c + vec2(0.0, 13.0),
            Align2::CENTER_CENTER,
            n,
            small.clone(),
            if on { theme::BRIGHT } else { theme::WEAK },
        );
        hit.on_hover_text(v["motion"].as_str().unwrap_or_default());
    }
    if let Some(n) = now {
        let c = to(n);
        g.circle_stroke(c, 7.0, Stroke::new(2.0, theme::GOOD));
        g.circle_filled(c, 2.5, theme::GOOD);
    }
    // Ein Doppelklick ins Leere stellt eine neue Aufnahme dorthin
    if back.double_clicked()
        && let Some(m) = back.interact_pointer_pos()
    {
        let new = [(m.x - r.center().x) / k.x, (r.center().y - m.y) / k.y];
        let new: Vec<Value> = new[..axes.len().clamp(1, 2)].iter().map(|x| tidy(*x as f64)).collect();
        let motion = all.get(pick).map_or(json!(""), |v| v["motion"].clone());
        let v = json!({ "motion": motion, "at": new });
        cx.ed.edit("Add a recording", |p| p.insert_item(s.thing, &s.at("blend.motions"), all.len(), v));
        pick = all.len();
    }
    if all.len() < 2 {
        ui.label(RichText::new("Double click puts another recording there").size(11.0).color(theme::FAINT));
    }
    if let Some(v) = all.get(pick) {
        let path = |k: &str| s.at(&format!("blend.motions.{pick}.{k}"));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let w = (ui.available_width() - 62.0).max(80.0);
            if let Some(n) = motion::one(ui, cx, v["motion"].as_str().unwrap_or_default(), false, w) {
                cx.ed.edit("Choose a recording", |p| p.set(s.thing, &path("motion"), json!(n)));
            }
            let on = v["mirror"] == true;
            let i = theme::icon(icons::SWAP).size(14.0);
            if widgets::tool(ui, true, on, i, "Left and right swapped", 24.0).clicked() {
                cx.ed.edit("Mirror a recording", |p| match on {
                    true => p.unset(s.thing, &path("mirror")),
                    false => p.set(s.thing, &path("mirror"), json!(true)),
                });
            }
            if all.len() > 1 && widgets::mini(ui, icons::TRASH, "Remove this recording").clicked() {
                cx.ed.edit("Remove a recording", |p| p.unset(s.thing, &s.at(&format!("blend.motions.{pick}"))));
            }
        });
        ui.horizontal(|ui| {
            for (i, a) in axes.iter().enumerate() {
                ui.label(RichText::new(*a).size(11.5).color(theme::WEAK));
                let old = v["at"][i].as_f64().unwrap_or(0.0);
                let mut x = old;
                if ui.add(DragValue::new(&mut x).speed(0.01).max_decimals(3)).changed() && x != old {
                    let to = path(&format!("at.{i}"));
                    cx.ed.step(ui.ctx(), "Move a recording", |p| p.set(s.thing, &to, tidy(x)));
                }
            }
        });
    }
    ui.data_mut(|d| d.insert_temp(id, pick.min(all.len().saturating_sub(1))));
}
