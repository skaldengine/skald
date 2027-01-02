mod shortcuts;

use crate::named::Named;
use crate::{
    editor::Cx,
    panel::{Home, Panel, PanelInfo},
    quality,
    theme::{self, icons, widgets},
};
use egui::{Align2, DragValue, FontId, ScrollArea, Sense, Ui, vec2};

pub const PANEL: PanelInfo = PanelInfo {
    id: "settings",
    title: "Settings",
    icon: icons::GEAR_SIX,
    help: "Shortcuts of all commands and the preferences of the editor",
    home: Home::Hidden,
    actions: &[],
    make: || Box::new(Settings::default()),
};
#[derive(Default)]
struct Settings {
    shortcuts: shortcuts::Shortcuts,
}
impl Panel for Settings {
    fn ui(&mut self, ui: &mut Ui, cx: &mut Cx) {
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            if widgets::section(ui, "Preferences", icons::SLIDERS_HORIZONTAL, true, |_| {}) {
                prefs(ui, cx);
            }
            ui.add_space(4.0);
            let mut reset = false;
            let open = widgets::section(ui, "Shortcuts", icons::KEYBOARD, true, |ui| {
                reset = widgets::mini(ui, icons::ARROW_COUNTER_CLOCKWISE, "All shortcuts back to those of the profile")
                    .clicked();
            });
            if reset {
                cx.ed.keys.reset();
            }
            if open {
                self.shortcuts.ui(ui, cx);
            }
        });
    }
}
fn prefs(ui: &mut Ui, cx: &mut Cx) {
    let p = &mut cx.ed.prefs;
    let row = |ui: &mut Ui, name: &str, tip: &str, f: &mut dyn FnMut(&mut Ui)| {
        ui.horizontal(|ui| {
            let (r, resp) = ui.allocate_exact_size(vec2(190.0, theme::ROW), Sense::hover());
            resp.says(name);
            let at = r.left_center() + vec2(10.0, 0.0);
            ui.painter().text(at, Align2::LEFT_CENTER, name, FontId::proportional(12.5), theme::text());
            let label = resp.on_hover_text(tip).id;
            ui.label_inputs_by(label, f);
        });
    };
    row(ui, "Size of the interface", "On top of the scale of the system", &mut |ui| {
        ui.add(DragValue::new(&mut p.zoom).range(0.6..=2.5).speed(0.01).max_decimals(2).suffix("×"))
            .node(|n| n.clear_label());
    });
    row(ui, "Frames per second", "At most, while editing", &mut |ui| {
        ui.add(DragValue::new(&mut p.fps).range(15..=240));
    });
    row(ui, "Quality of the pictures", quality::TIP, &mut |ui| quality::choice(ui, p));
    row(ui, "Mouse when looking around", "Degrees per pixel", &mut |ui| {
        ui.add(DragValue::new(&mut p.turn).range(0.02..=1.0).speed(0.005).max_decimals(3).suffix("°"))
            .node(|n| n.clear_label());
    });
    row(ui, "Backup of unsaved work", "Seconds between two backups in cache/editor", &mut |ui| {
        ui.add(DragValue::new(&mut p.autosave).range(2.0..=600.0).max_decimals(0).suffix(" s"))
            .node(|n| n.clear_label());
    });
    row(ui, "Changes of agents", "For all agents and all projects", &mut |ui| crate::review::buttons(ui, cx));
    let p = &mut cx.ed.prefs;
    row(ui, "Text editor", "{file} and {line} are filled in. Empty: the program of the system", &mut |ui| {
        ui.add(egui::TextEdit::singleline(&mut p.opener).desired_width(ui.available_width() - 6.0));
    });
}
