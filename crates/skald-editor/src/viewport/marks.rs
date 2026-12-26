use crate::named::Named;
use egui::{Pos2, Rect, Role, Sense, Ui, UiBuilder, Vec2};

pub struct Mark {
    pub name: String,
    pub at: Pos2,
    pub on: bool,
}
pub fn heard(ui: &Ui) -> bool {
    ui.ctx().accesskit_node_builder(ui.unique_id(), |_| ()).is_some()
}
pub fn group(ui: &mut Ui, title: &str, all: &[Mark]) {
    if all.is_empty() {
        return;
    }
    let c = ui.new_child(UiBuilder::new().max_rect(ui.max_rect()).id_salt(title));
    c.named(Role::Group, title);
    for (i, m) in all.iter().enumerate() {
        let r = Rect::from_center_size(m.at, Vec2::splat(8.0));
        c.interact(r, c.scope_id().with(i), Sense::hover()).named(Role::GraphicsSymbol, &m.name).on(m.on);
    }
}
