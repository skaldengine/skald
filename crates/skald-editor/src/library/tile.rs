//! Ein Bild der Bibliothek: ziehen, doppelt klicken, Kontextmenü, Angaben.
use super::Entry;
use crate::named::Named;
use crate::{
    asset::{Asset, AssetKind},
    editor::{Ask, Cx},
    files::size_text,
    theme::{self, icons},
    toast::Tone,
    viewport,
};
use egui::{
    Align2, Area, Color32, CornerRadius, DragAndDrop, FontId, Id, Order, Rect, RichText, Sense, Stroke, StrokeKind, Ui,
    Vec2, pos2, vec2,
};
use skald_core::assets::Assets;
use skald_edit::{Item, Value};
use std::collections::{BTreeMap, HashSet};

/// Rückgabe: angeklickt
pub fn ui(ui: &mut Ui, cx: &mut Cx, e: &Entry, size: Vec2, on: bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(size, Sense::click_and_drag());
    resp.named(egui::Role::Cell, &e.asset.name).on(on);
    if !ui.is_rect_visible(r) {
        return false;
    }
    let hot = resp.hovered() || resp.dragged();
    let g = ui.painter().clone();
    g.rect_filled(r, 6.0, if hot { theme::HOVER } else { theme::RAISED });
    let pic = Rect::from_min_size(r.min, vec2(r.width(), r.width())).shrink(1.0);
    picture(ui, cx, e, pic);
    let name = Rect::from_min_max(pos2(r.left(), pic.bottom()), r.max).shrink2(vec2(7.0, 0.0));
    let ink = if hot { theme::BRIGHT } else { theme::TEXT };
    g.text(name.left_center(), Align2::LEFT_CENTER, e.asset.kind.icon(), FontId::proportional(12.0), theme::FAINT);
    let text = fitting(ui, &e.asset.name, name.width() - 17.0);
    g.text(name.left_center() + vec2(17.0, 0.0), Align2::LEFT_CENTER, text, FontId::proportional(11.5), ink);
    if hot || on {
        let ink = if on { theme::ACCENT } else { theme::ACCENT_DIM };
        g.rect_stroke(r, 6.0, Stroke::new(1.0, ink), StrokeKind::Inside);
    }
    if resp.drag_started() {
        resp.dnd_set_drag_payload(e.asset.clone());
    }
    if resp.double_clicked() {
        run(cx, &e.asset);
    }
    resp.context_menu(|ui| menu(ui, cx, e));
    let hit = resp.clicked();
    if DragAndDrop::payload::<Asset>(ui.ctx()).is_none() {
        resp.on_hover_ui(|ui| facts(ui, cx, e));
    }
    hit
}
fn picture(ui: &Ui, cx: &mut Cx, e: &Entry, r: Rect) {
    let round = CornerRadius { nw: 5, ne: 5, sw: 0, se: 0 };
    ui.painter().rect_filled(r, round, theme::WELL);
    let Some(t) = cx.ed.library.thumbs.get(ui.ctx(), e) else {
        let c = theme::EDGE.gamma_multiply(0.8);
        let font = FontId::proportional(r.width() * 0.34);
        ui.painter().text(r.center(), Align2::CENTER_CENTER, e.asset.kind.icon(), font, c);
        return;
    };
    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let k = t.resolution_vec2();
    let r = Rect::from_center_size(r.center(), r.size() * (k / k.max_elem()));
    ui.painter().add(egui::epaint::RectShape::filled(r, round, Color32::WHITE).with_texture(t.id(), uv));
}
/// Name auf diese Breite gekürzt, in der Mitte: Am Ende stehen oft die Nummern
fn fitting(ui: &Ui, t: &str, w: f32) -> String {
    let wide = |t: &str| ui.painter().layout_no_wrap(t.into(), FontId::proportional(11.5), theme::TEXT).size().x;
    if wide(t) <= w {
        return t.into();
    }
    let c: Vec<char> = t.chars().collect();
    let cut = |keep: usize| {
        let back = keep / 3;
        let (a, b) = (&c[..keep - back], &c[c.len() - back..]);
        a.iter().chain(&['…']).chain(b).collect::<String>()
    };
    (3..c.len()).rev().map(cut).find(|t| wide(t) <= w).unwrap_or_else(|| "…".into())
}
fn facts(ui: &mut Ui, cx: &Cx, e: &Entry) {
    ui.label(theme::strong(&e.asset.name));
    let line = |ui: &mut Ui, t: String| drop(ui.label(RichText::new(t).size(11.5).color(theme::WEAK)));
    let model =
        cx.live.as_ref().filter(|_| e.asset.kind == AssetKind::Model).and_then(|l| l.a.models.get(&e.asset.name));
    if let Some(m) = model {
        let s = m.max - m.min;
        line(ui, format!("{:.2} × {:.2} × {:.2} m", s.x, s.y, s.z));
        if !m.materials.is_empty() {
            line(ui, format!("Materials: {}", m.materials.join(", ")));
        }
    }
    if e.asset.kind == AssetKind::Effect && !e.own {
        line(ui, "Comes with the engine. Changing it makes a copy in this game".into());
    } else {
        let whose = if e.own { "in this game" } else { "shared by all games" };
        line(ui, format!("{}, {whose}", size_text(e.bytes)));
        let short = e.file.strip_prefix(&cx.ed.root).unwrap_or(&e.file).to_string_lossy().replace('\\', "/");
        ui.label(RichText::new(short).monospace().size(10.5).color(theme::FAINT));
    }
    let what = match e.asset.kind {
        AssetKind::Material if viewport::stick::sticks(cx, &e.asset.name) => {
            "Drag it onto any surface. Double click: stick it where the camera looks"
        }
        AssetKind::Material => "Drag it onto a thing. Double click: put it on the selection",
        AssetKind::Sound => "Double click: listen",
        k if k.stands() => "Drag it into the picture. Double click: place it where the camera looks",
        _ => "Drag it onto a field of the inspector",
    };
    ui.label(RichText::new(what).size(11.0).color(theme::FAINT));
}
/// Das Naheliegende: hinstellen, anstreichen, anhören
fn run(cx: &mut Cx, a: &Asset) {
    match a.kind {
        AssetKind::Material if viewport::stick::sticks(cx, &a.name) => viewport::stick::stick(cx, &a.name),
        AssetKind::Material => {
            for i in cx.ed.select.items().to_vec() {
                if let Err(e) = viewport::put_on(cx, i, &a.name) {
                    cx.ed.toasts.add(Tone::Bad, format!("{e:#}"));
                }
            }
        }
        AssetKind::Sound => cx.ed.ask(Ask::Listen(a.name.clone())),
        k if k.stands() => viewport::place(cx, a),
        _ => {}
    }
}
fn menu(ui: &mut Ui, cx: &mut Cx, e: &Entry) {
    ui.set_min_width(220.0);
    let row = |ui: &mut Ui, on: bool, i: &str, t: &str| {
        let hit = ui.add_enabled(on, egui::Button::new(format!("{i}   {t}"))).clicked();
        if hit {
            ui.close();
        }
        hit
    };
    let k = e.asset.kind;
    let sticks = k == AssetKind::Material && viewport::stick::sticks(cx, &e.asset.name);
    let main = match k {
        AssetKind::Material if sticks => Some((icons::STICKER, "Stick it where the camera looks")),
        AssetKind::Material => Some((icons::PAINT_BUCKET, "Put on the selection")),
        AssetKind::Sound => Some((icons::PLAY, "Listen")),
        k if k.stands() => Some((icons::PLUS_CIRCLE, "Place where the camera looks")),
        _ => None,
    };
    let on = k != AssetKind::Material || sticks || !cx.ed.select.is_empty();
    if main.is_some_and(|(i, t)| row(ui, on, i, t)) {
        run(cx, &e.asset);
    }
    if k == AssetKind::Material && row(ui, true, icons::PALETTE, "Change it") {
        cx.ed.open_material(&e.asset.name);
    }
    if k == AssetKind::Effect {
        if row(ui, !cx.ed.select.is_empty(), icons::HAND_ARROW_DOWN, "Give it to the selection") {
            crate::effects::give(cx, &e.asset.name);
        }
        if row(ui, true, icons::SLIDERS_HORIZONTAL, "Change it") {
            cx.ed.open_effect(&e.asset.name);
        }
    }
    // Ein Bild ohne Text daneben hat noch keine Bewegungen
    let moves = k == AssetKind::Sprite && e.file.extension().is_some_and(|x| x == "toml");
    if moves && row(ui, true, icons::SLIDERS_HORIZONTAL, "Show it in motion") {
        cx.ed.open_figure(&format!("sprites/{}.toml", e.asset.name), "", "");
    }
    if k == AssetKind::Prefab && row(ui, !cx.ed.play.on(), icons::SIGN_IN, "Open a copy in the scene") {
        crate::inside::find(cx, &e.asset);
    }
    if row(ui, true, icons::SELECTION_ALL, "Select everything that uses it") {
        let used = uses(cx, &e.asset);
        cx.ed.toasts.add(Tone::Info, format!("Used by {}", crate::edits::count(used.len())));
        cx.ed.select.set(used);
    }
    if row(ui, true, icons::FILE_MAGNIFYING_GLASS, "Find it in all files") {
        cx.ed.find_in("find", &format!("\"{}\"", e.asset.name));
    }
    if k != AssetKind::Sound && row(ui, true, icons::EYEDROPPER, "Show what looks like it") {
        cx.ed.find_in("library", &format!("{}{}", super::LIKE, e.asset.name));
    }
    if row(ui, true, icons::COPY, "Copy the name") {
        ui.ctx().copy_text(e.asset.name.clone());
    }
    if let Some(what) = crate::naming::of(&e.asset).filter(|_| e.own) {
        ui.separator();
        crate::naming::menu(ui, cx, what, &e.asset.name);
        ui.separator();
    }
    let text = e.file.extension().is_some_and(|x| x == "toml") && (e.own || k != AssetKind::Effect);
    if text && row(ui, true, icons::FILE_TEXT, "Open the text") {
        let line = if k == AssetKind::Material { line_of(&e.file, &e.asset.name) } else { 1 };
        cx.ed.open_file(&format!("{}:{line}", e.file.display()));
    }
}
fn line_of(f: &std::path::Path, name: &str) -> usize {
    let t = std::fs::read_to_string(f).unwrap_or_default();
    t.lines().position(|l| l.trim_start().starts_with(&format!("[{name}]"))).unwrap_or(0) + 1
}
/// Alle Dinge der Szene, in deren Text der Name vorkommt
pub fn uses(cx: &mut Cx, a: &Asset) -> Vec<Item> {
    let is = |v: &Value| v.as_str() == Some(&a.name);
    // Ein Material hängt auch an jedem Modell, das es mitbringt
    let made: HashSet<String> = match &cx.live {
        Some(l) if a.kind == AssetKind::Material => {
            let all = l.a.models.iter().filter(|m| m.1.materials.contains(&a.name));
            all.map(|m| m.0.clone()).collect()
        }
        _ => HashSet::new(),
    };
    let made = |v: &Value| v.as_str().is_some_and(|m| made.contains(m));
    let key = |v: &Value| match a.kind {
        AssetKind::Model => is(&v["model"]) || v["models"].as_array().is_some_and(|m| m.iter().any(is)),
        AssetKind::Prefab => is(&v["prefab"]),
        AssetKind::Character => is(&v["character"]),
        AssetKind::Sprite => is(&v["sprite"]) || is(&v["sprite"]["image"]),
        AssetKind::Effect => is(&v["effect"]) || is(&v["effect"]["name"]),
        AssetKind::Material if is(&v["material"]) => true,
        AssetKind::Material => {
            let paint = v["paint"].as_object();
            paint.is_some_and(|p| p.values().any(is))
                || made(&v["model"]) && !paint.is_some_and(|p| p.contains_key(&a.name))
        }
        _ => false,
    };
    let list = cx.ed.docs.list();
    let p = &cx.ed.docs.p;
    let mut out = vec![];
    for i in list.iter() {
        if p.values(i.id).is_some_and(key) {
            out.push(i.id.into());
        } else if matches!(a.kind, AssetKind::Model | AssetKind::Material) {
            let rows = p.rows(i.id).into_iter().map(|r| Item::row(i.id, r));
            out.extend(rows.filter(|r| p.get(*r, "model").is_some_and(|m| is(&m) || made(&m))));
        }
    }
    out
}
/// Sieht ein Ding mit diesem Modell und diesem Tausch nach `name` aus?
pub fn wears(a: &Assets, model: &str, paint: Option<&BTreeMap<String, String>>, name: &str) -> bool {
    let Some(m) = a.models.get(model) else { return false };
    m.materials.iter().any(|m| paint.and_then(|p| p.get(m)).unwrap_or(m) == name)
}
/// Was gezogen wird, hängt klein an der Maus, solange es nicht schon im Bild steht
pub fn ghost(ui: &Ui, cx: &mut Cx) {
    let Some(a) = DragAndDrop::payload::<Asset>(ui.ctx()) else { return };
    let Some(m) = ui.ctx().pointer_latest_pos() else { return };
    if cx.ed.look.at.is_some() && cx.ed.look.rect.contains(m) && !ui.max_rect().contains(m) {
        return;
    }
    let Some(e) = cx.ed.library.get(&a).cloned() else { return };
    let area = Area::new(Id::unique("dragged asset")).order(Order::Tooltip).interactable(false);
    area.fixed_pos(m + vec2(12.0, 12.0)).show(ui.ctx(), |ui| {
        ui.set_opacity(0.9);
        let r = ui.allocate_exact_size(vec2(72.0, 72.0), Sense::hover()).0;
        picture(ui, cx, &e, r);
        ui.painter().rect_stroke(r, 5.0, Stroke::new(1.0, theme::ACCENT), StrokeKind::Inside);
    });
}
