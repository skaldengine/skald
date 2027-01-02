use super::{order, sheet::Sheet};
use crate::{
    editor::Cx,
    edits::{self, objects},
    inspector::text,
    named::Named,
    theme::{self, icons},
};
use egui::{Checkbox, Label, RichText, Role, Sense, Ui, Vec2, vec2};
use skald_edit::json;

pub fn ui(ui: &mut Ui, cx: &mut Cx, sheet: &Sheet) {
    let (last, i) = (sheet.items[sheet.items.len() - 1], sheet.at[sheet.at.len() - 1]);
    let all = &sheet.all;
    let many = sheet.items.len() > 1;
    let mut on = sheet.full.iter().all(|v| v.is_active());
    ui.horizontal(|ui| {
        let r = ui.add(Checkbox::without_text(&mut on));
        r.named(Role::CheckBox, "Active").on(on);
        if r.on_hover_text("Off: not drawn, no light, no sound, no script, with everything below").clicked() {
            cx.ed.act_on("object.set", &sheet.items, json!({ "key": "active", "value": on }));
        }
        let icon = sheet.full.last().map_or(icons::CUBE, order::strongest);
        ui.label(theme::icon(icon).size(20.0).color(theme::accent()));
        let title = if many { edits::count(sheet.items.len()) } else { objects::title(all, i) };
        if many || all.is_root(i) {
            ui.add(Label::new(theme::strong(title).size(14.0).color(theme::bright())).truncate());
            return;
        }
        let name = if all.is_named(i) { all.name(i) } else { "" };
        let new = ui.push_id(("name", last.thing.0, last.row.map(|r| r.0)), |ui| {
            let tag = ui.allocate_response(Vec2::ZERO, Sense::hover());
            tag.says("Name");
            let size = vec2(ui.available_width(), theme::ROW);
            let field = ui.label_inputs_by(tag.id, |ui| ui.allocate_ui(size, |ui| text::line(ui, name, true)));
            field.response.on_hover_text("Its name. What names it in the scene is changed along with it");
            field.inner
        });
        if let Some(new) = new.inner.filter(|n| n.trim() != name) {
            objects::rename(cx.ed, last, &new);
        }
    });
    if !many {
        ui.label(RichText::new(whereabouts(sheet, i)).size(11.0).color(theme::weak()));
    }
    let p = &cx.ed.docs.p;
    let Some(at) = p.info(last.thing).map(|info| format!("{}:{}", info.file, info.line)) else { return };
    let text = RichText::new(&at).monospace().size(11.0).color(theme::faint());
    let link = ui.add(Label::new(text).truncate().sense(Sense::click()));
    if link.on_hover_text("Open the file at this line").clicked() {
        cx.ed.open_file(&at);
    }
}
fn whereabouts(sheet: &Sheet, i: usize) -> String {
    let all = &sheet.all;
    if all.is_root(i) {
        return "The prefab itself".into();
    }
    let above = all.parent(i).filter(|up| !all.is_root(*up)).map(|up| {
        let made = all.prefab(up).map(|p| format!(" ({p})")).unwrap_or_default();
        format!("in {}{made}", all.name(up))
    });
    let own = all.prefab(i).map(|p| format!("made from the prefab {p}"));
    let words: Vec<String> = own.into_iter().chain(above).collect();
    if words.is_empty() { "Object".into() } else { words.join(", ") }
}
