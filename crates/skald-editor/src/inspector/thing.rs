//! Ein Ding der Szene nennen: eintippen, aus der Liste nehmen oder die Auswahl einsetzen.
use super::{form::Change, hints::Hint, numbers, schema::Field, text};
use crate::{
    editor::Cx,
    theme::{ROW, icons},
};
use egui::{Button, RichText, Ui, vec2};
use skald_edit::{Value, json};

/// `"name"`, bei Figuren auch `"name:knochen"`
pub fn name(ui: &mut Ui, cx: &mut Cx, now: &str, same: bool) -> Option<Change> {
    let mut out = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let w = ui.available_width() - 25.0;
        ui.allocate_ui(vec2(w, ROW), |ui| out = text::line(ui, now, same).map(|t| Change::All(json!(t))));
        let menu = ui.menu_button(RichText::new(icons::CROSSHAIR).size(12.5), |ui| {
            let list = cx.ed.docs.list();
            let chosen = cx.ed.select.primary().and_then(|i| list.iter().find(|x| x.id == i.thing));
            let mut names: Vec<&str> = list.iter().map(|i| i.name.as_str()).filter(|n| !n.is_empty()).collect();
            names.sort();
            if let Some(c) = chosen.filter(|c| !c.name.is_empty()) {
                if ui.button(format!("Selection: {}", c.name)).clicked() {
                    out = Some(Change::All(json!(c.name)));
                    ui.close();
                }
                ui.separator();
            }
            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                for n in names {
                    if ui.selectable_label(n == now, n).clicked() {
                        out = Some(Change::All(json!(n)));
                        ui.close();
                    }
                }
            });
        });
        crate::named::Named::named(&menu.response, egui::Role::Button, "Take a thing of the scene");
        menu.response.on_hover_text("Take a thing of the scene");
    });
    out
}
/// Drei Zahlen oder ein Name, das Zeichen davor schaltet um
pub fn point(ui: &mut Ui, cx: &mut Cx, f: &Field, vals: &[Value], same: bool) -> Option<Change> {
    let named = vals[0].is_string();
    let mut out = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let (icon, tip) = if named {
            (icons::CUBE, "A thing. Click for a fixed place")
        } else {
            (icons::MAP_PIN, "A fixed place. Click for a thing")
        };
        let b = Button::new(RichText::new(icon).size(12.5)).frame(false);
        if ui.add_sized(vec2(20.0, 20.0), b).on_hover_text(tip).clicked() {
            let place = || cx.live.as_ref().and_then(|l| here(&l.game.world.borrow(), vals[0].as_str()?));
            let old = || cx.ed.select.primary().map(|i| cx.ed.docs.name(i)).unwrap_or_default();
            out = Some(Change::All(if named { place().unwrap_or(json!([0, 0, 0])) } else { json!(old()) }));
            return;
        }
        out = if named {
            name(ui, cx, vals[0].as_str().unwrap_or_default(), same)
        } else {
            numbers::vector(ui, if f.hint == Hint::Point { Hint::Step(0.02, " m") } else { f.hint }, vals)
        };
    });
    out
}
/// Wo das Ding gerade steht
fn here(w: &skald_core::world::World, name: &str) -> Option<Value> {
    let e = w.get(w.find(name.split(':').next()?)?)?;
    Some(crate::pose::round(e.pos, 100.0))
}
