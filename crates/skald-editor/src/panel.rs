//! Bereiche des Editors: Schnittstelle und die eine Liste, in der alle stehen. Beschreibung in docs/en/editor.md
use crate::{action::Action, editor::Cx};
use egui::Ui;
use serde_json::Value;

/// Ein Bereich. Er zeigt und ändert, was in [`Cx`] steht, und behält für sich nur, was niemand sonst braucht.
pub trait Panel {
    /// Ein Bild. Schwere Arbeit gehört nicht hierher, sondern auf einen Thread
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx);
    /// Rechts in der Reiterleiste, solange der Bereich vorn liegt
    fn bar(&self, _ui: &mut Ui, _cx: &mut Cx) {}
    /// Rand um den Inhalt. Bilder und Listen füllen ihre Fläche selbst
    fn margin(&self) -> i8 {
        8
    }
    /// Was mit der Anordnung der Fenster gespeichert wird
    fn state(&self) -> Value {
        Value::Null
    }
    fn restore(&mut self, _state: &Value) {}
}

/// Wo ein Bereich aufgeht, wenn er zum ersten Mal geöffnet wird
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Home {
    Centre,
    Left,
    Right,
    Bottom,
    /// Öffnet sich rechts, aber nur auf Wunsch
    Hidden,
}

/// Eintrag in [`PANELS`]
pub struct PanelInfo {
    /// Kennung in gespeicherten Anordnungen, ändert sich nie
    pub id: &'static str,
    pub title: &'static str,
    /// Zeichen aus [`crate::theme::icons`]
    pub icon: &'static str,
    /// Ein Satz für Menü und Befehlssuche
    pub help: &'static str,
    pub home: Home,
    /// Eigene Befehle, sie erscheinen in Menü, Befehlssuche und Tastenliste
    pub actions: &'static [Action],
    pub make: fn() -> Box<dyn Panel>,
}

/// Alle Bereiche. Ein neuer braucht nur eine Zeile hier.
pub const PANELS: &[&PanelInfo] = &[
    &crate::tree::PANEL,
    &crate::history::PANEL,
    &crate::viewport::PANEL,
    &crate::library::PANEL,
    &crate::console::PANEL,
    &crate::find::PANEL,
    &crate::sequence::PANEL,
    &crate::story::PANEL,
    &crate::data::PANEL,
    &crate::code::PANEL,
    &crate::sound::PANEL,
    &crate::player::PANEL,
    &crate::bots::PANEL,
    &crate::profile::PANEL,
    &crate::inspector::PANEL,
    &crate::environment::PANEL,
    &crate::material::PANEL,
    &crate::shaders::PANEL,
    &crate::effects::PANEL,
    &crate::moves::PANEL,
    &crate::clips::PANEL,
    &crate::flat2d::tileset::PANEL,
    &crate::flat2d::figure::PANEL,
    &crate::review::PANEL,
    &crate::settings::PANEL,
    &crate::projects::settings::PANEL,
    &crate::start::PANEL,
    &crate::manual::PANEL,
];

pub fn find(id: &str) -> Option<&'static PanelInfo> {
    PANELS.iter().copied().find(|p| p.id == id)
}
