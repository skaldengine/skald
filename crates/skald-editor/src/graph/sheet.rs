//! Was alle Bereiche mit einem Graphen teilen: die offene Datei, ihre Auswahl oben, Graph links und Felder rechts.
use super::{Graph, View};
use crate::{
    editor::Cx,
    theme::{self, widgets},
};
use egui::Ui;
use std::sync::Arc;

/// Ein offener Text mit seinem Graphen
#[derive(Default)]
pub struct Sheet {
    /// Name ohne Ordner und Endung, leer: keiner
    pub name: String,
    /// Gewählter Kasten
    pub pick: Option<String>,
    pub view: View,
    graph: Option<(u64, Arc<Graph>)>,
}
impl Sheet {
    pub fn open(&mut self, name: &str) {
        if self.name != name {
            *self = Self { name: name.into(), ..Default::default() };
        }
    }
    /// Neu gerechnet, sobald sich ein Text geändert hat
    pub fn graph(&mut self, revision: u64, make: impl FnOnce() -> Graph) -> Arc<Graph> {
        if self.graph.as_ref().is_none_or(|g| g.0 != revision) {
            self.graph = Some((revision, Arc::new(make())));
        }
        self.graph.as_ref().unwrap().1.clone()
    }
}
/// Auswahl einer Datei. Rückgabe: die neu gewählte
pub fn choose(ui: &mut Ui, cx: &Cx, dir: &str, ext: &str, now: &str, none: &str) -> Option<String> {
    let all = cx.live.as_ref().map_or_else(|| on_disk(cx, dir, ext), |l| l.a.list(dir, ext));
    let mut out = None;
    let shown = if now.is_empty() { none } else { now };
    let list =
        egui::ComboBox::from_id_salt(dir).width(150.0).selected_text(shown).icon(widgets::caret).show_ui(ui, |ui| {
            for n in &all {
                if ui.selectable_label(*n == now, n).clicked() {
                    out = Some(n.clone());
                }
            }
            if all.is_empty() {
                ui.weak("This game has none yet");
            }
        });
    crate::named::Named::named(&list.response, egui::Role::ComboBox, none);
    // Gibt es nur einen, muss niemand wählen
    out.or_else(|| all.first().filter(|_| now.is_empty()).cloned())
}
/// Solange das Spiel noch lädt
fn on_disk(cx: &Cx, dir: &str, ext: &str) -> Vec<String> {
    let all = skald_core::files::walk(cx.ed.docs.p.game().join(dir)).into_iter();
    let mut v: Vec<String> = all
        .filter(|p| p.extension().is_some_and(|e| e == ext))
        .filter_map(|p| Some(p.file_stem()?.to_str()?.to_string()))
        .collect();
    v.sort();
    v
}
/// Graph links, Bearbeiten rechts
pub fn halves(ui: &mut Ui, wide: bool) -> (egui::Rect, egui::Rect) {
    let all = ui.available_rect_before_wrap();
    let side = if wide { (all.width() * 0.36).clamp(250.0, 520.0) } else { 0.0 };
    let (a, b) = all.split_left_right_at_x(all.right() - side);
    if side > 0.0 {
        ui.painter().vline(b.left(), b.y_range(), egui::Stroke::new(1.0, theme::LINE));
    }
    (a, b.shrink2(egui::vec2(8.0, 6.0)))
}
/// Dateiname aus einer Eingabe
pub fn file_name(name: &str) -> Option<String> {
    let n = name.trim().to_lowercase().replace([' ', '/', '\\', '.'], "_");
    (!n.is_empty()).then_some(n)
}
