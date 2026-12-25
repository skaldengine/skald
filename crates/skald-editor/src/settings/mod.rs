//! Tasten und Einstellungen: jeder Befehl mit seiner Taste, ein Klick belegt sie neu.
use crate::named::Named;
use crate::{
    action,
    editor::Cx,
    fuzzy,
    panel::{Home, Panel, PanelInfo},
    theme::{self, icons, widgets},
};
use egui::{Align2, Color32, DragValue, FontId, RichText, ScrollArea, Sense, Stroke, StrokeKind, Ui, vec2};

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
    search: String,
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
                reset =
                    widgets::mini(ui, icons::ARROW_COUNTER_CLOCKWISE, "All shortcuts back to the usual ones").clicked();
            });
            if reset {
                cx.ed.keys.reset();
            }
            if open {
                self.keys(ui, cx);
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
            ui.painter().text(at, Align2::LEFT_CENTER, name, FontId::proportional(12.5), theme::TEXT);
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
    row(ui, "Mouse when looking around", "Degrees per pixel", &mut |ui| {
        ui.add(DragValue::new(&mut p.turn).range(0.02..=1.0).speed(0.005).max_decimals(3).suffix("°"))
            .node(|n| n.clear_label());
    });
    row(ui, "Backup of unsaved work", "Seconds between two backups in cache/editor", &mut |ui| {
        ui.add(DragValue::new(&mut p.autosave).range(2.0..=600.0).max_decimals(0).suffix(" s"))
            .node(|n| n.clear_label());
    });
    row(ui, "Text editor", "{file} and {line} are filled in. Empty: the program of the system", &mut |ui| {
        ui.add(egui::TextEdit::singleline(&mut p.opener).desired_width(ui.available_width() - 6.0));
    });
}
impl Settings {
    fn keys(&mut self, ui: &mut Ui, cx: &mut Cx) {
        ui.add_space(4.0);
        widgets::search(ui, &mut self.search, "Search the commands");
        ui.add_space(4.0);
        ui.spacing_mut().item_spacing.y = 0.0;
        for (n, a) in action::all().iter().filter(|a| fuzzy::score(&self.search, a.title).is_some()).enumerate() {
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 25.0), Sense::click());
            let g = ui.painter();
            let waiting = cx.ed.keys.waiting == Some(a.id);
            let fill = match (waiting, resp.hovered(), n % 2) {
                (true, ..) => theme::SELECT,
                (_, true, _) => theme::HOVER,
                (.., 1) => theme::STRIPE,
                _ => Color32::TRANSPARENT,
            };
            g.rect_filled(r, 3.0, fill);
            let left = Align2::LEFT_CENTER;
            g.text(r.left_center() + vec2(10.0, 0.0), left, a.icon, FontId::proportional(14.0), theme::WEAK);
            g.text(r.left_center() + vec2(34.0, 0.0), left, a.title, FontId::proportional(12.5), theme::TEXT);
            let text = if waiting { "Press a key …".into() } else { cx.ed.keys.text(a) };
            resp.named(egui::Role::Row, a.title).holds(&text);
            if !text.is_empty() {
                let ink = if waiting { theme::ACCENT } else { theme::BRIGHT };
                let job = g.layout_no_wrap(text, FontId::proportional(11.5), ink);
                let cap = job.size() + vec2(12.0, 4.0);
                let k = Align2::RIGHT_CENTER.anchor_size(r.right_center() - vec2(28.0, 0.0), cap);
                g.rect(k, 4.0, theme::WELL, Stroke::new(1.0, theme::EDGE), StrokeKind::Inside);
                g.galley(k.min + vec2(6.0, 2.0), job, ink);
            }
            let own = cx.ed.keys.own.contains_key(a.id);
            let back = r.with_min_x(r.right() - 24.0);
            let b = ui.interact(back, ui.scope_id().with((a.id, "back")), Sense::click());
            b.named(egui::Role::Button, &format!("Usual keys of {}", a.title));
            if own {
                let font = FontId::proportional(12.5);
                ui.painter().text(back.center(), Align2::CENTER_CENTER, icons::ARROW_U_UP_LEFT, font, theme::WEAK);
            }
            if own && b.on_hover_text(format!("Back to {}", if a.keys.is_empty() { "none" } else { a.keys })).clicked()
            {
                cx.ed.keys.set(a.id, None);
            } else if resp.on_hover_text("Click, then press the new keys. Escape keeps the old ones").clicked() {
                cx.ed.keys.waiting = if waiting { None } else { Some(a.id) };
            }
        }
        ui.add_space(8.0);
        let where_ = "Stored in cache/editor/keys.toml and prefs.toml, for all games of this folder";
        ui.label(RichText::new(where_).size(11.0).color(theme::FAINT));
    }
}
