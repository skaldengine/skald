//! Mehrere offene Szenen: Reiter über dem Bild. Jede behält Auswahl, Kamera und Ungespeichertes, auch wenn man sie
//! verlässt, denn alle Texte liegen im selben Projekt.
use crate::named::Named as _;
use crate::{
    action::Action,
    editor::{Ask, Cx, Editor},
    files,
    theme::{self, icons},
};
use egui::{Align2, FontId, Sense, Stroke, Ui, vec2};
use skald_edit::{Item, Named};
use std::collections::HashMap;

#[derive(Default)]
pub struct Tabs {
    pub open: Vec<String>,
    now: String,
    /// Auswahl der anderen
    kept: HashMap<String, Vec<Item>>,
    /// Skripte und Tests lassen die Reiter des Benutzers in Ruhe
    pub apart: bool,
}
pub const ACTIONS: &[Action] = &[
    Action::new("scene.next", "Next open scene", "Ctrl+Tab", |cx| step(cx, 1))
        .icon(icons::ARROW_RIGHT)
        .menu("File")
        .when(several)
        .gap(),
    Action::new("scene.close", "Close this scene", "Ctrl+W", |cx| {
        let now = cx.ed.docs.scene.clone();
        close(cx, &now);
    })
    .icon(icons::X)
    .menu("File")
    .when(several),
];
fn several(cx: &Cx) -> bool {
    cx.ed.tabs.open.len() > 1
}
fn step(cx: &mut Cx, by: usize) {
    let t = &cx.ed.tabs.open;
    let at = t.iter().position(|s| *s == cx.ed.docs.scene).unwrap_or(0);
    let to = t[(at + by) % t.len()].clone();
    cx.ed.ask(Ask::Scene(to));
}
/// Reiter schließen. Ungespeichertes bleibt im Projekt und wird weiter mitgespeichert
fn close(cx: &mut Cx, name: &str) {
    let t = &mut cx.ed.tabs;
    let Some(at) = t.open.iter().position(|s| s == name).filter(|_| t.open.len() > 1) else { return };
    t.open.remove(at);
    t.kept.remove(name);
    let next = t.open[at.min(t.open.len() - 1)].clone();
    if cx.ed.docs.scene == name {
        cx.ed.ask(Ask::Scene(next));
    }
    cx.ed.store_tabs();
}
impl Tabs {
    /// Dieselbe Szene unter anderem Namen, an ihrem Platz und mit ihrer Auswahl
    pub(crate) fn renamed(&mut self, from: &str, to: &str) {
        self.open.retain(|s| s != to);
        self.open.iter_mut().chain([&mut self.now]).filter(|s| s.as_str() == from).for_each(|s| *s = to.into());
        if let Some(k) = self.kept.remove(from) {
            self.kept.insert(to.into(), k);
        }
    }
}
impl Editor {
    /// Einmal je Bild: Hat jemand die Szene gewechselt?
    pub fn watch_tabs(&mut self) {
        if self.tabs.now == self.docs.scene {
            return;
        }
        if self.tabs.now.is_empty() {
            if !self.tabs.apart {
                self.tabs.open = files::read_json(&self.dir().join("open.json"));
            }
            let dir = self.root.game(&self.game).join("scenes");
            self.tabs.open.retain(|s| dir.join(format!("{s}.toml")).is_file());
        }
        let now = self.docs.scene.clone();
        let old = std::mem::replace(&mut self.tabs.now, now.clone());
        if !old.is_empty() {
            // Was in einem offenen Prefab gewählt war, gehört nicht zur Szene
            let part = |i: &Item| self.docs.p.info(i.thing).is_some_and(|x| x.file.starts_with("prefabs/"));
            let items = self.select.items().iter().copied().filter(|i| !part(i)).collect();
            self.tabs.kept.insert(old.clone(), items);
        }
        let back = self.tabs.kept.remove(&now).unwrap_or_default();
        self.select.set(back.into_iter().filter(|i| self.docs.p.exists(*i)).collect::<Vec<_>>());
        if !self.tabs.open.contains(&now) {
            // Neues öffnet neben dem, woher man kam
            let at = self.tabs.open.iter().position(|s| *s == old).map_or(self.tabs.open.len(), |i| i + 1);
            self.tabs.open.insert(at, now);
        }
        self.store_tabs();
    }
    pub(crate) fn store_tabs(&self) {
        if self.tabs.apart {
            return;
        }
        if let Err(e) = files::write_json(&self.dir().join("open.json"), &self.tabs.open) {
            log::warn!("The open scenes could not be remembered: {e:#}");
        }
    }
}
/// Rechts neben den Reitern des Bildbereichs, von rechts nach links
pub fn bar(ui: &mut Ui, cx: &mut Cx) {
    if crate::theme::widgets::mini(ui, icons::PLUS, "Open another scene").clicked() {
        cx.ed.palette = Some(crate::shell::Palette::scenes());
    }
    let unsaved = cx.ed.docs.p.unsaved_files();
    for s in cx.ed.tabs.open.clone().iter().rev() {
        let prefix = format!("scenes/{s}");
        let dirty = unsaved.iter().any(|f| f.strip_prefix(&prefix).is_some_and(|r| r == ".toml" || r.starts_with('/')));
        chip(ui, cx, s, dirty);
    }
}
fn chip(ui: &mut Ui, cx: &mut Cx, name: &str, dirty: bool) {
    let on = cx.ed.docs.scene == name;
    let ink = if on { theme::BRIGHT } else { theme::WEAK };
    let text = ui.painter().layout_no_wrap(name.into(), FontId::proportional(12.0), ink);
    let (r, resp) = ui.allocate_exact_size(vec2(text.size().x + 34.0, 22.0), Sense::click());
    resp.named(egui::Role::Tab, name).on(on).holds(if dirty { "unsaved" } else { "saved" });
    let g = ui.painter();
    let fill = if on { theme::SELECT } else { theme::RAISED };
    let line = if resp.hovered() { theme::EDGE } else { theme::LINE };
    g.rect(r, 5.0, fill, Stroke::new(1.0, line), egui::StrokeKind::Inside);
    g.galley(r.left_center() + vec2(9.0, -text.size().y / 2.0), text, ink);
    let x = egui::Rect::from_center_size(r.right_center() - vec2(12.0, 0.0), vec2(16.0, 20.0));
    let hot = ui.rect_contains_pointer(x) && cx.ed.tabs.open.len() > 1;
    let (mark, c) = match (hot || resp.hovered() && !dirty, dirty) {
        (true, _) => (icons::X, if hot { theme::BRIGHT } else { theme::FAINT }),
        (_, true) => (icons::DOT_OUTLINE, theme::ACCENT),
        _ => ("", theme::FAINT),
    };
    ui.painter().text(
        x.center(),
        Align2::CENTER_CENTER,
        mark,
        FontId::proportional(if dirty { 16.0 } else { 11.0 }),
        c,
    );
    let tip = if dirty { "This scene has unsaved changes" } else { "Switch to this scene. Middle click closes it" };
    if resp.middle_clicked() || resp.clicked() && hot {
        close(cx, name);
    } else if resp.clicked() && !on {
        cx.ed.ask(Ask::Scene(name.into()));
    }
    resp.context_menu(|ui| {
        ui.set_min_width(180.0);
        crate::naming::menu(ui, cx, Named::Scene, name);
    });
    resp.on_hover_text(tip);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_renamed_scene_keeps_its_place_and_its_selection() {
        let mut t = Tabs { open: vec!["a".into(), "b".into(), "c".into()], now: "b".into(), ..Default::default() };
        t.kept.insert("a".into(), vec![]);
        t.renamed("a", "mill");
        t.renamed("b", "barn");
        assert_eq!(t.open, ["mill", "barn", "c"]);
        assert_eq!(t.now, "barn");
        assert!(t.kept.contains_key("mill") && !t.kept.contains_key("a"));
    }
}
