//! Alle Skripte des Spiels, nach dem sortiert, was sie sind.
use crate::{
    data::row,
    editor::Cx,
    naming,
    theme::{self, icons, widgets},
};
use egui::{ComboBox, ScrollArea, Ui, vec2};
use skald_edit::Named;
use std::time::{Duration, Instant};

const GROUPS: [(&str, &str); 4] = [
    ("Scenes", icons::FILM_SLATE),
    ("Shared", icons::CODE),
    ("Building blocks", icons::PUZZLE_PIECE),
    ("Test players", icons::ROBOT),
];

#[derive(Default)]
pub struct Shelf {
    read: Option<Instant>,
    /// Gruppe aus [`GROUPS`] und Datei
    all: Vec<(usize, String)>,
    find: String,
}
impl Shelf {
    /// Höchstens alle paar Sekunden
    pub fn scan(&mut self, cx: &Cx) {
        if self.read.is_some_and(|t| t.elapsed() < Duration::from_secs(2)) {
            return;
        }
        self.read = Some(Instant::now());
        let p = &cx.ed.docs.p;
        let mut all: Vec<String> = p.files().filter(|f| f.ends_with(".luau")).map(String::from).collect();
        for dir in ["scripts", "bots"] {
            let disk = skald_core::files::walk(p.game().join(dir)).into_iter();
            let disk = disk.filter_map(|f| Some(f.strip_prefix(p.game()).ok()?.to_str()?.replace('\\', "/")));
            all.extend(disk.filter(|f| f.ends_with(".luau") && p.has(f)));
        }
        all.sort();
        all.dedup();
        self.all = all.into_iter().map(|f| (group(&f, |s| p.has(&format!("scenes/{s}.toml"))), f)).collect();
        self.all.sort();
    }
    pub fn list(&mut self, ui: &mut Ui, cx: &mut Cx) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let w = ui.available_width() - 28.0;
            ui.allocate_ui(vec2(w, 26.0), |ui| widgets::search(ui, &mut self.find, "Search the scripts"));
            if widgets::mini(ui, icons::FILE_PLUS, "New script").clicked() {
                cx.ed.run("script.new");
            }
        });
        ui.add_space(4.0);
        let changed = cx.ed.docs.p.unsaved_files();
        let want = self.find.to_lowercase();
        let all: Vec<_> = self.all.iter().filter(|f| f.1.to_lowercase().contains(&want)).collect();
        let mut open = None;
        ScrollArea::vertical().auto_shrink(false).id_salt("scripts").show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for own in all.chunk_by(|a, b| a.0 == b.0) {
                let (title, icon) = GROUPS[own[0].0];
                let shown = widgets::section(ui, title, icon, true, |ui| {
                    ui.add_space(6.0);
                    ui.label(theme::small(own.len().to_string()).color(theme::FAINT));
                });
                for (_, f) in own.iter().filter(|_| shown) {
                    let more = if changed.contains(f) { "●" } else { "" };
                    let r = row(ui, *f == cx.ed.code.file, 24.0, "", short(f), more);
                    if r.clicked() {
                        open = Some(f.clone());
                    }
                    if let Some((what, name)) = named(cx, f) {
                        r.context_menu(|ui| {
                            ui.set_min_width(200.0);
                            naming::menu(ui, cx, what, &name);
                        });
                    }
                }
                ui.add_space(4.0);
            }
            if all.is_empty() {
                ui.weak("No script is called like this");
            }
        });
        if let Some(f) = open {
            cx.ed.open_script(&f, None);
        }
    }
    /// In einem schmalen Bereich
    pub fn choose(&mut self, ui: &mut Ui, cx: &mut Cx) {
        let now = cx.ed.code.file.clone();
        let shown = if now.is_empty() { "Choose a script" } else { &now };
        let mut open = None;
        let b = ComboBox::from_id_salt("script").width(ui.available_width() - 8.0).selected_text(shown);
        let list = b.icon(widgets::caret).height(420.0).show_ui(ui, |ui| {
            for (_, f) in &self.all {
                if ui.selectable_label(*f == now, f.as_str()).clicked() {
                    open = Some(f.clone());
                }
            }
        });
        crate::named::Named::named(&list.response, egui::Role::ComboBox, "Script");
        if let Some(f) = open {
            cx.ed.open_script(&f, None);
        }
    }
}
/// Das Skript einer Szene geht nur mit ihr. Testspieler haben kein eigenes Fenster dafür
fn named(cx: &Cx, file: &str) -> Option<(Named, String)> {
    let (what, name) = Named::of_file(file)?;
    let scene = cx.ed.docs.p.has(&format!("scenes/{name}.toml"));
    Some((if scene { Named::Scene } else { what }, name.into()))
}
fn group(file: &str, scene: impl Fn(&str) -> bool) -> usize {
    match file.strip_prefix("scripts/").and_then(|f| f.strip_suffix(".luau")) {
        Some(n) if scene(n) => 0,
        Some(n) if n.starts_with("parts/") => 2,
        None if file.starts_with("bots/") => 3,
        _ => 1,
    }
}
fn short(f: &str) -> &str {
    let f = f.strip_suffix(".luau").unwrap_or(f);
    ["scripts/parts/", "scripts/", "bots/"].iter().find_map(|d| f.strip_prefix(d)).unwrap_or(f)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scripts_have_their_place() {
        let of = |f: &str| GROUPS[group(f, |s| s == "mill")].0;
        assert_eq!(of("scripts/mill.luau"), "Scenes");
        assert_eq!(of("scripts/ui/hud.luau"), "Shared");
        assert_eq!(of("scripts/parts/lamp.luau"), "Building blocks");
        assert_eq!(of("bots/walk.luau"), "Test players");
        assert_eq!((short("scripts/parts/lamp.luau"), short("scripts/ui/hud.luau")), ("lamp", "ui/hud"));
    }
}
