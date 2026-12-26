use super::{
    fields,
    forms::Line,
    sheet::{Part, Sheet},
};
use crate::{
    editor::Cx,
    edits::objects::is_object,
    named::Named,
    theme::{self, icons, widgets},
};
use egui::{Checkbox, RichText, Role, Ui};
use skald_edit::json;

pub fn ui(ui: &mut Ui, cx: &mut Cx, sheet: &Sheet, part: &Part, filter: &str) {
    let named = part.title.to_lowercase().contains(&filter.to_lowercase());
    let lines: Vec<&Line> = part.lines.iter().filter(|l| named || fields::hit(l, filter)).collect();
    if !named && lines.is_empty() {
        return;
    }
    let way = format!("{}.active", part.word);
    let now = sheet.values(&cx.ed.docs.p, &way).iter().all(|v| *v != false);
    let (mut on, mut gone) = (now, false);
    let open = widgets::section_as(ui, &part.word, &part.title, part.icon, true, |ui| {
        let tip = format!("Remove {}", part.title);
        gone = widgets::mini(ui, icons::TRASH, &tip).on_hover_text(&tip).clicked();
        if part.known {
            let r = ui.add(Checkbox::without_text(&mut on));
            r.named(Role::CheckBox, &format!("{} on", part.title)).on(on);
            r.on_hover_text("Off: it stays here and does nothing");
        }
    });
    if gone {
        return remove(cx, sheet, part);
    }
    if on != now {
        cx.ed.act_on("object.set", &sheet.items, json!({ "key": way, "value": on }));
    }
    if !open && filter.is_empty() {
        return;
    }
    if !part.known {
        return trouble(ui, cx, part);
    }
    ui.spacing_mut().item_spacing.y = 1.0;
    if !part.file.is_empty() {
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            let text = RichText::new(&part.file).monospace().size(11.0).color(theme::FAINT);
            let link = ui.add(egui::Label::new(text).truncate().sense(egui::Sense::click()));
            if link.on_hover_text("Open the script").clicked() {
                cx.ed.open_file(&part.file);
            }
        });
    }
    if lines.is_empty() && !part.help.is_empty() {
        ui.label(RichText::new(&part.help).size(11.5).color(theme::WEAK));
    }
    lines.into_iter().for_each(|l| fields::line(ui, cx, sheet, l));
    ui.add_space(5.0);
}
fn remove(cx: &mut Cx, sheet: &Sheet, part: &Part) {
    if part.known {
        cx.ed.act_on("component.remove", &sheet.items, json!({ "name": part.word }));
        return;
    }
    let items: Vec<_> = sheet.items.iter().copied().filter(|i| is_object(&cx.ed.docs.p, *i)).collect();
    cx.ed.edit(&format!("Remove {}", part.word), |p| items.iter().try_for_each(|i| p.unset(*i, &part.word)));
}
fn trouble(ui: &mut Ui, cx: &mut Cx, part: &Part) {
    let none = || format!("There is no component '{}'. Remove it, or write the script for it", part.word);
    let text = cx.ed.failed_script(&part.word).unwrap_or_else(none);
    ui.add(egui::Label::new(RichText::new(text).size(12.0).color(theme::BAD)).wrap());
    let file = format!("scripts/components/{}.luau", part.word);
    if cx.ed.docs.p.has(&file) && ui.button("Open the script").clicked() {
        cx.ed.open_file(&file);
    }
    ui.add_space(5.0);
}
