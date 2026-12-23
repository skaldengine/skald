//! Rechtsklick auf den Namen eines Feldes: zurück zur Vorgabe, Werte kopieren und bei anderen Dingen einsetzen.
use super::{
    form::{put, reset},
    schema::{self, Field},
};
use crate::editor::Cx;
use egui::{Button, Ui};
use skald_edit::{Item, Value};

pub fn menu(ui: &mut Ui, cx: &mut Cx, items: &[Item], f: &Field, own: bool) {
    if ui.add_enabled(own, Button::new("Back to the default")).clicked() {
        reset(cx, items, f);
        ui.close();
    }
    if ui.button("Copy the key").clicked() {
        ui.ctx().copy_text(f.path.clone());
        ui.close();
    }
    ui.separator();
    if ui.button("Copy the value").clicked() {
        let v = cx.ed.docs.p.value(items[0], &f.path).unwrap_or(f.default.clone());
        ui.ctx().copy_text(v.to_string());
        cx.ed.values = vec![(f.path.clone(), v)];
        ui.close();
    }
    let all = section(cx, items[0], f);
    let title = format!("Copy all {} of \"{}\"", all.len(), f.section);
    if all.len() > 1 && ui.button(title).on_hover_text("What the text says, not the defaults").clicked() {
        cx.ed.values = all;
        ui.close();
    }
    let new = apt(cx, items[0], f);
    let title = match new.as_slice() {
        [one] => format!("Paste {} = {}", one.0, super::form::short(&one.1)),
        all => format!("Paste {} values", all.len()),
    };
    if !new.is_empty() && ui.button(title).clicked() {
        cx.ed.edit("Paste values", |p| {
            for (path, v) in &new {
                for i in items {
                    if v.is_null() { p.unset(*i, path)? } else { put(p, *i, path, v)? }
                }
            }
            Ok(())
        });
        ui.close();
    }
}
/// Was in diesem Abschnitt im Text steht
fn section(cx: &Cx, i: Item, f: &Field) -> Vec<(String, Value)> {
    let p = &cx.ed.docs.p;
    let Some(info) = p.info(i.thing) else { return vec![] };
    let all = schema::fields(info.kind, &info.key).iter().filter(|x| x.section == f.section && x.path != "name");
    all.filter_map(|x| Some((x.path.clone(), p.get(i, &x.path)?))).collect()
}
/// Was vom Kopierten hier ein Feld hat
fn apt(cx: &Cx, i: Item, f: &Field) -> Vec<(String, Value)> {
    let Some(info) = cx.ed.docs.p.info(i.thing) else { return vec![] };
    let all = schema::fields(info.kind, &info.key);
    let has = |path: &str| path == f.path || all.iter().any(|x| x.path == path);
    cx.ed.values.iter().filter(|v| has(&v.0)).cloned().collect()
}
