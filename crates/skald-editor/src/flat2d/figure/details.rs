//! Rechts: die Felder des gewählten Stücks, ohne eines die des ganzen Bogens.
use super::read::{Doc, Sort};
use crate::{
    data,
    editor::Cx,
    inspector::{form, schema::Field},
    theme::{self, icons, widgets},
};
use egui::{RichText, ScrollArea, Ui};
use skald_edit::{ThingId, json};
use std::sync::Arc;

pub fn ui(ui: &mut Ui, cx: &mut Cx, doc: &Doc) {
    let pick = cx.ed.flat.figs.pick.clone();
    let q = pick.as_ref().and_then(|(sort, name)| doc.find(*sort, name));
    ui.horizontal(|ui| {
        let title = pick.as_ref().map_or("The whole sheet", |p| p.1.as_str());
        ui.label(theme::strong(title));
        if let Some((sort, _)) = &pick {
            ui.label(RichText::new(sort.key()).size(11.5).color(theme::FAINT));
        }
        let Some(q) = q else { return };
        if widgets::mini(ui, icons::TRASH, "Delete it").clicked() {
            let label = format!("Delete {} {}", q.sort.key(), q.name);
            if cx.ed.edit(&label, |p| p.unset(q.id, &q.at)).is_some() {
                let figs = &mut cx.ed.flat.figs;
                figs.pick = None;
                if q.sort.moves() {
                    figs.clip.clear();
                }
            }
        }
    });
    ui.add_space(3.0);
    if let (Some((sort, name)), None) = (&pick, q) {
        return tag(ui, cx, *sort, name);
    }
    ScrollArea::vertical().auto_shrink(false).id_salt(("details", &pick.map(|p| p.1))).show(ui, |ui| {
        let (id, at) = q.map_or((doc.root, ""), |q| (q.id, q.at.as_str()));
        ui.push_id((id, at), |ui| {
            let all = fields(cx, id, at);
            form::show(ui, cx, &[id.into()], &all, "");
        });
    });
}
/// Aus Aseprite: Hier steht noch nichts dazu
fn tag(ui: &mut Ui, cx: &mut Cx, sort: Sort, name: &str) {
    let t = "This comes from the file of Aseprite. Its text can add events, and what follows it.";
    ui.label(RichText::new(t).size(12.0).color(theme::WEAK));
    ui.add_space(4.0);
    if ui.button(format!("{}  Add a table for it", icons::PLUS)).clicked() {
        let (file, key) = (cx.ed.flat.figs.path(), format!("{}.{}", sort.key(), data::quoted(name)));
        cx.ed.edit(&format!("Add {key}"), |p| data::put(p, &file, &key, false, json!({})));
    }
}
/// Die Felder aus der Anleitung, neu nach jeder Änderung
fn fields(cx: &mut Cx, id: ThingId, at: &str) -> Arc<Vec<Field>> {
    let (p, figs) = (&cx.ed.docs.p, &mut cx.ed.flat.figs);
    let now = p.revision();
    if let Some(f) = figs.fields.as_ref().filter(|f| f.0 == now && f.1 == id && f.2 == at) {
        return f.3.clone();
    }
    let all = Arc::new(p.info(id).map_or(vec![], |i| data::below(p, &i, at)));
    figs.fields = Some((now, id, at.into(), all.clone()));
    all
}
