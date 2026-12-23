//! Befehle des Editors: Menü, Befehlssuche und Tasten zeigen dieselbe Liste.
use crate::{editor::Cx, panel::PANELS};
use std::sync::OnceLock;

/// Ein Befehl
pub struct Action {
    /// Kennung für Tastenbelegung und Skripte, z. B. `file.save`
    pub id: &'static str,
    pub title: &'static str,
    /// Übliche Tasten, z. B. `Ctrl+Shift+S`, leer = keine
    pub keys: &'static str,
    pub icon: &'static str,
    /// Menü, in dem er steht. Leer = nur in der Befehlssuche. `File/New` macht ein Untermenü
    pub menu: &'static str,
    /// Strich darüber
    pub gap: bool,
    pub run: fn(&mut Cx),
    /// Geht er gerade?
    pub on: fn(&Cx) -> bool,
    /// Ist er eingeschaltet? Nur für Schalter
    pub checked: Option<fn(&Cx) -> bool>,
}
impl Action {
    pub const fn new(id: &'static str, title: &'static str, keys: &'static str, run: fn(&mut Cx)) -> Self {
        Self { id, title, keys, icon: "", menu: "", gap: false, run, on: |_| true, checked: None }
    }
    pub const fn icon(self, icon: &'static str) -> Self {
        Self { icon, ..self }
    }
    pub const fn menu(self, menu: &'static str) -> Self {
        Self { menu, ..self }
    }
    pub const fn gap(self) -> Self {
        Self { gap: true, ..self }
    }
    pub const fn when(self, on: fn(&Cx) -> bool) -> Self {
        Self { on, ..self }
    }
    pub const fn toggle(self, checked: fn(&Cx) -> bool) -> Self {
        Self { checked: Some(checked), ..self }
    }
}

/// Alle Befehle: erst die allgemeinen, dann die der Bereiche
pub fn all() -> &'static [&'static Action] {
    static ALL: OnceLock<Vec<&'static Action>> = OnceLock::new();
    ALL.get_or_init(|| {
        let own = crate::commands::LISTS.iter().copied().flatten();
        own.chain(PANELS.iter().flat_map(|p| p.actions)).collect()
    })
}
pub fn find(id: &str) -> Option<&'static Action> {
    all().iter().copied().find(|a| a.id == id)
}
