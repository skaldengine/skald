use crate::{editor::Cx, panel::PANELS};
use std::sync::OnceLock;

pub struct Action {
    pub id: &'static str,
    pub title: &'static str,
    pub keys: &'static str,
    pub icon: &'static str,
    pub menu: &'static str,
    pub gap: bool,
    pub run: fn(&mut Cx),
    pub on: fn(&Cx) -> bool,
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
