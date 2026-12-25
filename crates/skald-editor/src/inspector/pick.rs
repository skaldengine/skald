//! Felder, die etwas aus der Bibliothek nennen: Modell, Himmel, Materialien. Man sucht in einer Liste oder zieht es darauf.
use crate::named::Named;
use crate::{
    asset::{Asset, AssetKind},
    editor::Cx,
    fuzzy,
    theme::{self, icons},
};
use egui::{Align2, Button, DragAndDrop, FontId, Id, Popup, RichText, ScrollArea, Sense, Stroke, Ui, vec2};
use skald_core::scene::AUTO;
use skald_edit::{Item, Value, json};

/// Ein Name mit Knopf. Rückgabe: ein anderer Name
pub fn one(ui: &mut Ui, cx: &mut Cx, k: AssetKind, now: &str, same: bool) -> Option<String> {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), theme::ROW), Sense::click());
    resp.named(egui::Role::ComboBox, "").holds(if same { now } else { "—" });
    let r = r.shrink2(vec2(0.0, 1.0));
    let drop = DragAndDrop::payload::<Asset>(ui.ctx()).filter(|a| a.kind == k);
    let hot = drop.is_some() && ui.rect_contains_pointer(r);
    let line = match (hot, drop.is_some(), resp.hovered()) {
        (true, ..) => Stroke::new(2.0, theme::ACCENT),
        (_, true, _) => Stroke::new(1.0, theme::ACCENT_DIM),
        (.., true) => Stroke::new(1.0, theme::EDGE),
        _ => Stroke::new(1.0, theme::LINE),
    };
    let g = ui.painter();
    g.rect(r, 4.0, theme::WELL, line, egui::StrokeKind::Inside);
    let known = now.is_empty() || cx.ed.library.has(k, now)
        // Eben erst angelegt: Die Bibliothek liest gleich nach
        || k == AssetKind::Effect && cx.ed.docs.p.files().any(|f| f == format!("effects/{now}.toml"))
        || k == AssetKind::Material && cx.ed.docs.p.table("materials.toml", now).is_some();
    let (text, ink) = match () {
        _ if !same => ("—", theme::WEAK),
        _ if now.is_empty() => ("none", theme::FAINT),
        _ if !known => (now, theme::BAD),
        _ => (now, theme::TEXT),
    };
    g.text(r.left_center() + vec2(8.0, 0.0), Align2::LEFT_CENTER, k.icon(), FontId::proportional(13.0), theme::WEAK);
    let clip = g.with_clip_rect(r.with_max_x(r.right() - 18.0).intersect(ui.clip_rect()));
    clip.text(r.left_center() + vec2(27.0, 0.0), Align2::LEFT_CENTER, text, FontId::proportional(12.5), ink);
    g.text(
        r.right_center() - vec2(10.0, 0.0),
        Align2::CENTER_CENTER,
        icons::CARET_DOWN,
        FontId::proportional(10.0),
        theme::FAINT,
    );
    if hot && ui.input(|i| i.pointer.any_released()) {
        return DragAndDrop::take_payload::<Asset>(ui.ctx()).map(|a| a.name.clone());
    }
    let mut out = None;
    let tip = if known { "Choose, or drop something here from the library" } else { "This does not exist" };
    let resp = resp.on_hover_text(tip);
    resp.node(|n| n.clear_label());
    if known && !now.is_empty() && matches!(k, AssetKind::Material | AssetKind::Effect) {
        // Mit eigener Nummer, sonst ginge zugleich die Liste auf
        Popup::context_menu(&resp).id(resp.id.with("change")).show(|ui| {
            if ui.button(format!("{}   Change {now}", icons::SLIDERS_HORIZONTAL)).clicked() {
                if k == AssetKind::Effect {
                    cx.ed.open_effect(now)
                } else {
                    cx.ed.open_material(now)
                }
                ui.close();
            }
        });
    }
    let search = resp.id.with("search");
    if resp.clicked() {
        ui.data_mut(|d| d.remove::<String>(search));
    }
    Popup::menu(&resp).width(280.0).show(|ui| out = list(ui, cx, k, now, search));
    out
}
/// Was für eine Zone aus der Ferne dasteht: von der Engine gemacht oder ein eigenes Modell
pub fn stand_in(ui: &mut Ui, cx: &mut Cx, k: AssetKind, now: &str, same: bool) -> Option<String> {
    let mut auto = same && now == AUTO;
    let field = |ui: &mut Ui| {
        let tip = "The engine shows the zone from afar as one coarse mesh with a texture of its own";
        if ui.checkbox(&mut auto, "made from the zone").on_hover_text(tip).changed() {
            return Some(if auto { AUTO.into() } else { String::new() });
        }
        if auto { None } else { one(ui, cx, k, now, same) }
    };
    ui.vertical(field).inner
}
/// Suchbare Liste. Rückgabe: Name, leer heißt keiner
fn list(ui: &mut Ui, cx: &mut Cx, k: AssetKind, now: &str, id: Id) -> Option<String> {
    let old: Option<String> = ui.data(|d| d.get_temp(id));
    let fresh = old.is_none();
    let mut q = old.unwrap_or_default();
    let r = ui.add(
        egui::TextEdit::singleline(&mut q).hint_text("Search").desired_width(f32::INFINITY).margin(vec2(8.0, 5.0)),
    );
    if fresh {
        r.request_focus();
    }
    let mut hits: Vec<(i32, String)> =
        cx.ed.library.names(k).filter_map(|n| fuzzy::score(&q, n).map(|s| (s, n.to_string()))).collect();
    if !q.is_empty() {
        hits.sort_by_key(|h| -h.0);
    }
    let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    let mut out = hits.first().filter(|_| enter && !q.is_empty()).map(|h| h.1.clone());
    ui.data_mut(|d| d.insert_temp(id, q));
    if !now.is_empty()
        && ui.add(Button::new(RichText::new(format!("{}   none", icons::X)).color(theme::WEAK)).frame(false)).clicked()
    {
        out = Some(String::new());
    }
    ScrollArea::vertical().max_height(300.0).auto_shrink([false, true]).show_rows(ui, 22.0, hits.len(), |ui, range| {
        for (_, n) in &hits[range] {
            if ui.selectable_label(n == now, format!("{}   {n}", k.icon())).clicked() {
                out = Some(n.clone());
            }
        }
    });
    if out.is_some() {
        ui.close();
    }
    out
}
/// Mehrere Namen untereinander
pub fn many(ui: &mut Ui, cx: &mut Cx, k: AssetKind, v: &Value) -> Option<Value> {
    let mut all: Vec<String> =
        v.as_array().into_iter().flatten().filter_map(|n| n.as_str().map(String::from)).collect();
    let mut changed = false;
    ui.vertical(|ui| {
        for i in 0..=all.len() {
            let now = all.get(i).cloned().unwrap_or_default();
            if let Some(n) = ui.push_id(i, |ui| one(ui, cx, k, &now, true)).inner {
                match (i < all.len(), n.is_empty()) {
                    (true, true) => drop(all.remove(i)),
                    (true, false) => all[i] = n,
                    (false, _) => all.push(n),
                }
                changed = true;
                return;
            }
        }
    });
    changed.then(|| json!(all))
}
/// Materialien des Modells, jedes gegen ein anderes tauschbar
pub fn paint(ui: &mut Ui, cx: &mut Cx, items: &[Item], v: &Value) -> Option<Value> {
    let mut have: Vec<String> = vec![];
    if let Some(l) = &cx.live {
        let w = l.game.world.borrow();
        // Ist ein Teil eines Prefabs offen, zählt dessen Modell und nicht das erste des Exemplars
        let part = cx.ed.part_ids().into_iter().take(1);
        let ids = part.chain(items.iter().take(20).flat_map(|i| cx.ed.docs.map.ids(*i).into_iter().take(1)));
        let ids = ids.take(if cx.ed.part_ids().is_empty() { 20 } else { 1 });
        let models: Vec<_> = ids.filter_map(|id| w.get(id)).filter_map(|e| l.a.models.get(&e.model)).collect();
        for m in models.iter().flat_map(|m| &m.materials).filter(|m| !m.is_empty()) {
            if !have.contains(m) {
                have.push(m.clone());
            }
        }
    }
    if have.is_empty() {
        ui.label(
            RichText::new(if cx.live.is_none() { "after loading" } else { "needs a model" })
                .size(12.0)
                .color(theme::FAINT),
        );
        return None;
    }
    let mut now = v.as_object().cloned().unwrap_or_default();
    let mut changed = false;
    ui.vertical(|ui| {
        for m in &have {
            let with = now.get(m).and_then(|x| x.as_str()).unwrap_or(m).to_string();
            if have.len() > 1 {
                ui.label(RichText::new(m).size(10.5).color(theme::FAINT));
            }
            if let Some(n) = ui.push_id(m, |ui| one(ui, cx, AssetKind::Material, &with, true)).inner {
                if n.is_empty() || n == *m {
                    now.remove(m)
                } else {
                    now.insert(m.clone(), json!(n))
                };
                changed = true;
            }
        }
    });
    changed.then_some(Value::Object(now))
}
