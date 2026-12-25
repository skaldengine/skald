use crate::{action::Action, editor::Cx};
use egui::Ui;
use serde_json::Value;

pub trait Panel {
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx);
    fn bar(&self, _ui: &mut Ui, _cx: &mut Cx) {}
    fn margin(&self) -> i8 {
        8
    }
    fn state(&self) -> Value {
        Value::Null
    }
    fn restore(&mut self, _state: &Value) {}
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Home {
    Centre,
    Left,
    Right,
    Bottom,
    Hidden,
}

pub struct PanelInfo {
    pub id: &'static str,
    pub title: &'static str,
    pub icon: &'static str,
    pub help: &'static str,
    pub home: Home,
    pub actions: &'static [Action],
    pub make: fn() -> Box<dyn Panel>,
}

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
