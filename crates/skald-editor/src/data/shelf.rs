//! Listen links und in der Mitte zeichnen: die Dateien des Spiels und die Tabellen der offenen Datei.
use super::{edit, kinds, list::Entry};
use crate::named::Named;
use crate::{
    editor::Cx,
    theme::{self, ROW, icons, widgets},
};
use egui::{Align2, Color32, FontId, Response, ScrollArea, Sense, Ui, pos2, vec2};
use std::time::{Duration, Instant};

/// Szenen und Prefabs haben eigene Bereiche, der Rest sind große Ordner ohne Text
const SKIP: [&str; 9] = ["scenes", "prefabs", "models", "textures", "skies", "sounds", "speech", "pictures", "motions"];

/// Alle Textdateien, höchstens alle paar Sekunden gelesen
pub fn scan(cx: &mut Cx) {
    if cx.ed.data.files.as_ref().is_some_and(|f| f.0.elapsed() < Duration::from_secs(3)) {
        return;
    }
    if let Some(live) = &cx.live {
        kinds::brought::learn(&live.a.packs);
    }
    let game = cx.ed.docs.p.game().to_path_buf();
    let mut all: Vec<String> = cx.ed.docs.p.files().map(String::from).collect();
    let dirs = std::fs::read_dir(&game).into_iter().flatten().flatten();
    for e in dirs.filter(|e| !SKIP.contains(&&*e.file_name().to_string_lossy())) {
        for f in if e.path().is_dir() { skald_core::files::walk(e.path()) } else { vec![e.path()] } {
            if let Some(f) = f.strip_prefix(&game).ok().and_then(|f| f.to_str()) {
                all.push(f.replace('\\', "/"));
            }
        }
    }
    all.retain(|f| f.ends_with(".toml") && !SKIP.contains(&f.split('/').next().unwrap_or_default()));
    // Die Reihenfolge der Arten, Unbekanntes dahinter
    let of = |f: &str| kinds::KINDS.iter().position(|k| k.at == kinds::of(f).at);
    let place = |f: &String| of(f).or(of("facts.toml").filter(|_| !f.contains('/'))).unwrap_or(usize::MAX);
    all.sort_by_cached_key(|f| (place(f), f.clone()));
    all.dedup();
    cx.ed.data.files = Some((Instant::now(), all));
}
fn known(cx: &Cx) -> Vec<String> {
    cx.ed.data.files.as_ref().map(|f| f.1.clone()).unwrap_or_default()
}
/// Ohne Ordner und Endung. Dateien im Ordner des Spiels haben keinen
fn short(f: &str) -> &str {
    let f = f.strip_suffix(".toml").unwrap_or(f);
    f.split_once('/').map_or(f, |f| f.1)
}
pub fn files(ui: &mut Ui, cx: &mut Cx) {
    let mut find = std::mem::take(&mut cx.ed.data.find);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let w = ui.available_width() - 28.0;
        ui.allocate_ui(vec2(w, 26.0), |ui| widgets::search(ui, &mut find, "Search the files"));
        if widgets::mini(ui, icons::FILE_PLUS, "New text file").clicked() {
            cx.ed.run("data.new");
        }
    });
    ui.add_space(4.0);
    let changed = cx.ed.docs.p.unsaved_files();
    let mut all = known(cx);
    all.retain(|f| f.to_lowercase().contains(&find.to_lowercase()));
    let mut open = None;
    ScrollArea::vertical().auto_shrink(false).id_salt("files").show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for own in all.chunk_by(|a, b| kinds::title(a) == kinds::title(b)) {
            let (title, icon) = (kinds::title(&own[0]), kinds::of(&own[0]).icon);
            let few = own.len() < 12 || !find.is_empty();
            let open_now = widgets::section(ui, &title, icon, few, |ui| {
                ui.add_space(6.0);
                ui.label(theme::small(own.len().to_string()).color(theme::FAINT));
            });
            for f in own.iter().filter(|_| open_now) {
                let more = if changed.contains(f) { "●" } else { "" };
                if row(ui, *f == cx.ed.data.file, 24.0, "", short(f), more).clicked() {
                    open = Some(f.clone());
                }
            }
            ui.add_space(4.0);
        }
        if all.is_empty() {
            ui.weak("No file is called like this");
        }
    });
    cx.ed.data.find = find;
    if let Some(f) = open {
        cx.ed.open_data(&f);
    }
}
/// In einem schmalen Bereich
pub fn choose(ui: &mut Ui, cx: &mut Cx) {
    let now = cx.ed.data.file.clone();
    let shown = if now.is_empty() { "Choose a file" } else { &now };
    let mut open = None;
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.add_space(6.0);
        let b = egui::ComboBox::from_id_salt("file").width(ui.available_width() - 14.0).selected_text(shown);
        let list = b.icon(widgets::caret).height(420.0).show_ui(ui, |ui| {
            for f in known(cx) {
                if ui.selectable_label(f == now, &f).clicked() {
                    open = Some(f);
                }
            }
        });
        list.response.named(egui::Role::ComboBox, "File");
    });
    if let Some(f) = open {
        cx.ed.open_data(&f);
    }
}
pub fn tables(ui: &mut Ui, cx: &mut Cx, kind: &'static kinds::Kind, all: &[Entry]) {
    let mut seek = std::mem::take(&mut cx.ed.data.seek);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let w = ui.available_width() - 30.0;
        ui.allocate_ui(vec2(w, 26.0), |ui| widgets::search(ui, &mut seek, "Search in this file"));
        edit::add(ui, cx, kind);
    });
    ui.add_space(4.0);
    let hit = |e: &&Entry| format!("{} {}", e.group, e.title).to_lowercase().contains(&seek.to_lowercase());
    let all: Vec<&Entry> = all.iter().filter(hit).collect();
    let mut pick = None;
    ScrollArea::vertical().auto_shrink(false).id_salt("tables").show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for own in all.chunk_by(|a, b| a.group == b.group) {
            let group = &own[0].group;
            if !group.is_empty() {
                ui.add_space(4.0);
                let (r, head) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
                head.says(group);
                let title = crate::inspector::names::plain(group);
                let font = FontId::proportional(11.5);
                ui.painter().text(r.left_center() + vec2(6.0, 0.0), Align2::LEFT_CENTER, title, font, theme::FAINT);
            }
            for e in own {
                let on = cx.ed.data.pick.as_ref().is_some_and(|p| p.0 == e.id && p.1 == e.at);
                let depth = if group.is_empty() { 6.0 } else { 16.0 };
                if row(ui, on, depth, "", &e.title, "").clicked() {
                    pick = Some((e.id, e.at.clone()));
                }
            }
        }
    });
    cx.ed.data.seek = seek;
    if pick.is_some() {
        cx.ed.data.pick = pick;
        ui.memory_mut(|m| m.focused().into_iter().for_each(|f| m.surrender_focus(f)));
    }
}
/// Zeile einer Dateiliste. `more` steht rechts, meist der Punkt für Ungespeichertes
pub fn row(ui: &mut Ui, on: bool, depth: f32, icon: &str, text: &str, more: &str) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    resp.named(egui::Role::Row, text).on(on);
    if !ui.is_rect_visible(r) {
        return resp;
    }
    let fill = match (on, resp.hovered()) {
        (true, _) => theme::SELECT,
        (_, true) => theme::HOVER,
        _ => Color32::TRANSPARENT,
    };
    ui.painter().rect_filled(r, 3.0, fill);
    let ink = if on { theme::BRIGHT } else { theme::TEXT };
    let mut x = r.left() + depth;
    if !icon.is_empty() {
        ui.painter().text(pos2(x, r.center().y), Align2::LEFT_CENTER, icon, FontId::proportional(13.0), theme::WEAK);
        x += 20.0;
    }
    let t = widgets::cut(ui, text, 12.5, ink, r.right() - x - 16.0);
    let long = t.elided;
    ui.painter().galley(pos2(x, r.center().y - t.size().y / 2.0), t, ink);
    let at = r.right_center() - vec2(6.0, 0.0);
    ui.painter().text(at, Align2::RIGHT_CENTER, more, FontId::proportional(9.0), theme::ACCENT);
    if long { resp.on_hover_text(text) } else { resp }
}
