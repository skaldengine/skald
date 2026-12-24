//! Rechts neben dem Bild: die gewählte Kachel mit ihrer Form, einem Stück Karte zum Ausprobieren und allen Feldern.
//! Ohne gewählte Kachel stehen hier die Felder des ganzen Satzes.
use super::{firm, laid, read::Set, trial};
use crate::{
    data,
    editor::Cx,
    flat2d::Art,
    inspector::{form, schema::Field},
    theme::{self, icons, widgets},
};
use egui::{RichText, ScrollArea, Ui};
use std::sync::Arc;

pub fn ui(ui: &mut Ui, cx: &mut Cx, s: &Set, art: Option<&Art>) {
    let name = cx.ed.flat.sets.tile.clone();
    let t = s.find(&name);
    ui.horizontal(|ui| {
        ui.label(theme::strong(t.map_or("The whole set", |t| t.name.as_str())));
        let Some(t) = t else { return };
        if widgets::mini(ui, icons::ARROW_LEFT, "Back to the whole set").clicked() {
            cx.ed.flat.sets.tile.clear();
        }
        if widgets::mini(ui, icons::TRASH, "Delete this tile").clicked() {
            cx.ed.edit(&format!("Delete the tile {}", t.name), |p| p.unset(t.id, &t.at));
        }
    });
    ui.add_space(3.0);
    ScrollArea::vertical().auto_shrink(false).id_salt(("details", &name)).show(ui, |ui| {
        if let Some(t) = t {
            firm::ui(ui, cx, s, t, art);
            ui.add_space(6.0);
            match laid(cx) {
                Ok(l) => trial::ui(ui, cx, s, t, &l),
                Err(e) => {
                    ui.label(RichText::new(e).size(11.5).color(theme::WARN));
                }
            }
            ui.add_space(6.0);
        }
        let (id, at) = t.map_or((s.root, ""), |t| (t.id, t.at.as_str()));
        ui.push_id((id, at), |ui| {
            let all = fields(cx, id, at);
            form::show(ui, cx, &[id.into()], &all, "");
        });
    });
}
/// Die Felder aus der Anleitung, neu nach jeder Änderung
fn fields(cx: &mut Cx, id: skald_edit::ThingId, at: &str) -> Arc<Vec<Field>> {
    let (p, sets) = (&cx.ed.docs.p, &mut cx.ed.flat.sets);
    let now = p.revision();
    if let Some(f) = sets.fields.as_ref().filter(|f| f.0 == now && f.1 == at) {
        return f.2.clone();
    }
    let all = Arc::new(p.info(id).map_or(vec![], |i| data::below(p, &i, at)));
    sets.fields = Some((now, at.into(), all.clone()));
    all
}
