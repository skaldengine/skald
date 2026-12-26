mod add;
mod change;
mod differs;
mod fields;
mod forms;
mod head;
mod list;
mod object;
pub mod order;
mod part;
mod place;
mod row;
mod sheet;

pub use object::dragged;

use crate::{
    editor::Cx,
    theme::{self, icons, widgets},
};
use egui::{Context, Id, RichText, ScrollArea, Ui};
use sheet::Sheet;
use skald_edit::Item;
use std::sync::Arc;

fn asked() -> Id {
    Id::unique("a component to add")
}
pub fn ask_for(ctx: &Context, component: String) {
    ctx.data_mut(|d| d.insert_temp(asked(), component));
}

#[derive(Default)]
pub struct Form {
    sheet: Option<Arc<Sheet>>,
    draft: Option<add::Draft>,
}

impl Form {
    pub fn ui(&mut self, ui: &mut Ui, cx: &mut Cx, items: &[Item], filter: &mut String) {
        let fresh = self.sheet.as_ref().is_none_or(|s| s.items != items);
        let before = self.sheet.clone().filter(|_| fresh);
        if fresh {
            self.draft = None;
        }
        self.sheet = Sheet::read(&mut cx.ed.docs, items, self.sheet.take());
        let Some(sheet) = self.sheet.clone() else { return };
        if let Some(word) = ui.data_mut(|d| d.remove_temp::<String>(asked())) {
            filter.clear();
            self.draft = add::begin(cx, &sheet, &word);
        }
        head::ui(ui, cx, &sheet);
        ui.add_space(4.0);
        widgets::search(ui, filter, "Filter the fields");
        ui.add_space(4.0);
        let foot = if sheet.changes.is_empty() { 0.0 } else { 34.0 };
        let height = (ui.available_height() - foot).max(40.0);
        let mut scroll = ScrollArea::vertical().auto_shrink(false).max_height(height);
        if fresh && before.is_none_or(|old| !old.has_same_parts(&sheet)) {
            scroll = scroll.vertical_scroll_offset(0.0);
        }
        scroll.show(ui, |ui| self.sections(ui, cx, &sheet, filter));
        differs::ui(ui, cx, &sheet);
    }
    fn sections(&mut self, ui: &mut Ui, cx: &mut Cx, sheet: &Sheet, filter: &str) {
        place::ui(ui, cx, sheet, filter);
        let at = sheet.parts.iter().position(|p| order::rank(&p.word) > 2).unwrap_or(sheet.parts.len());
        let (seen, rest) = sheet.parts.split_at(at);
        seen.iter().for_each(|part| part::ui(ui, cx, sheet, part, filter));
        let drawn = !seen.is_empty();
        if drawn || sheet.look.iter().any(|l| sheet.is_written(&l.path)) || !filter.is_empty() {
            group(ui, cx, sheet, ("Look", icons::PALETTE), &sheet.look, filter);
        }
        rest.iter().for_each(|part| part::ui(ui, cx, sheet, part, filter));
        group(ui, cx, sheet, ("Object", icons::CUBE), &sheet.rest, filter);
        if !sheet.some.is_empty() && filter.is_empty() {
            let text = format!("Only some of them have: {}", sheet.some.join(", "));
            ui.add(egui::Label::new(RichText::new(text).size(11.5).color(theme::WEAK)).wrap());
        }
        if filter.is_empty() {
            add::ui(ui, cx, sheet, &mut self.draft);
        }
        ui.add_space(8.0);
    }
}
fn group(ui: &mut Ui, cx: &mut Cx, sheet: &Sheet, title: (&str, &str), lines: &[forms::Line], filter: &str) {
    let hits: Vec<&forms::Line> = lines.iter().filter(|l| fields::hit(l, filter)).collect();
    if hits.is_empty() {
        return;
    }
    let written = lines.iter().any(|l| sheet.is_written(&l.path));
    let open = widgets::section(ui, title.0, title.1, written, |_| {});
    if open || !filter.is_empty() {
        ui.spacing_mut().item_spacing.y = 1.0;
        hits.into_iter().for_each(|l| fields::line(ui, cx, sheet, l));
        ui.add_space(5.0);
    }
}
