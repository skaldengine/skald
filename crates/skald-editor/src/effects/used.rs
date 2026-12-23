//! Wer in der Szene einen Effekt hat.
use crate::{
    asset::Asset,
    editor::Cx,
    library::uses,
    theme::{self, icons, widgets},
};
use egui::{RichText, Ui};

/// Eine Zeile: wie viele Dinge der Szene ihn haben
pub fn ui(ui: &mut Ui, cx: &mut Cx, a: &Asset) {
    let n = cx.live.as_ref().map_or(0, |l| {
        let w = l.game.world.borrow();
        w.entities.iter().filter(|e| e.effect.as_ref().is_some_and(|d| d.name == a.name)).count()
    });
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let t = match n {
            0 => "No thing of this scene has it".to_string(),
            n => format!("On {} in this scene", crate::edits::count(n)),
        };
        ui.label(RichText::new(t).size(11.5).color(theme::FAINT));
        if n > 0 && widgets::mini(ui, icons::SELECTION_ALL, "Select them").clicked() {
            let all = uses(cx, a);
            cx.ed.select.set(all);
        }
        let some = !cx.ed.select.is_empty();
        if some && widgets::mini(ui, icons::HAND_ARROW_DOWN, "Give it to the selection").clicked() {
            super::give(cx, &a.name);
        }
    });
}
