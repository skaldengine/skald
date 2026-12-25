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

const HIERARCHY: PanelInfo =
    PanelInfo { title: "Hierarchy", help: "Everything in the scene, as a tree", ..crate::tree::PANEL };
const SCENE: PanelInfo = PanelInfo { title: "Scene", ..crate::viewport::PANEL };

/// Alle Bereiche. Ein neuer braucht nur eine Zeile hier.
const LISTS: &[&[&PanelInfo]] = &[
    &[&HIERARCHY, &crate::history::PANEL, &SCENE],
    crate::play::PANELS,
    crate::library::PANELS,
    &[&crate::console::PANEL, &crate::find::PANEL, &crate::sequence::PANEL, &crate::story::PANEL],
    crate::data::PANELS,
    &[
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
    ],
    crate::screens::PANELS,
    crate::packages::PANELS,
    crate::versions::PANELS,
    crate::build::PANELS,
    crate::debug::PANELS,
    &[&crate::settings::PANEL, &crate::projects::settings::PANEL, &crate::start::PANEL, &crate::manual::PANEL],
];
const COUNT: usize = {
    let (mut list, mut count) = (0, 0);
    while list < LISTS.len() {
        count += LISTS[list].len();
        list += 1;
    }
    count
};
const ALL: [&PanelInfo; COUNT] = {
    let mut all = [LISTS[0][0]; COUNT];
    let (mut list, mut count) = (0, 0);
    while list < LISTS.len() {
        let mut nr = 0;
        while nr < LISTS[list].len() {
            all[count] = LISTS[list][nr];
            nr += 1;
            count += 1;
        }
        list += 1;
    }
    all
};
pub const PANELS: &[&PanelInfo] = &ALL;

pub fn find(id: &str) -> Option<&'static PanelInfo> {
    PANELS.iter().copied().find(|p| p.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_panel_is_there_once() {
        let mut ids: Vec<&str> = PANELS.iter().map(|p| p.id).collect();
        assert_eq!((ids[0], ids[2]), ("outline", "viewport"));
        assert_eq!(LISTS.iter().map(|l| l.len()).sum::<usize>(), ids.len());
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), PANELS.len());
        assert!(["library", "data", "manual"].iter().all(|id| find(id).is_some()));
    }
}
