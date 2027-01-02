use super::sheet::Sheet;
use crate::{
    drag::Load,
    editor::Cx,
    inspector::text,
    named::Named,
    theme::{self, ROW, icons},
    tree::Dragged,
};
use egui::{
    Context, DragAndDrop, PopupCloseBehavior, RichText, ScrollArea, Stroke, StrokeKind, Ui,
    containers::menu::{MenuButton, MenuConfig},
    vec2,
};
use skald_edit::{Item, Value};

pub fn dragged(ctx: &Context) -> Option<Vec<Item>> {
    if let Some(Load::Objects(items)) = DragAndDrop::payload::<Load>(ctx).as_deref() {
        return Some(items.clone());
    }
    let all = DragAndDrop::payload::<Dragged>(ctx)?;
    Some(all.0.iter().map(|t| Item::from(*t)).collect())
}
fn words(cx: &Cx, sheet: &Sheet, items: &[Item]) -> Vec<String> {
    let from = sheet.at[0];
    let of = |i: &Item| {
        let (all, to) = cx.ed.docs.p.object_at(*i)?;
        (all.file() == sheet.all.file()).then(|| all.word(from, to))
    };
    items.iter().filter_map(of).collect()
}
fn target(ui: &mut Ui, cx: &Cx, sheet: &Sheet, body: impl FnOnce(&mut Ui)) -> Option<Vec<String>> {
    let body = ui.scope(body).response;
    let items = dragged(ui.ctx())?;
    let hot = ui.rect_contains_pointer(body.rect);
    let line = if hot { Stroke::new(2.0, theme::accent()) } else { Stroke::new(1.0, theme::accent_dim()) };
    ui.painter().rect_stroke(body.rect, 4.0, line, StrokeKind::Inside);
    if !hot || !ui.input(|i| i.pointer.any_released()) {
        return None;
    }
    DragAndDrop::clear_payload(ui.ctx());
    Some(words(cx, sheet, &items)).filter(|w| !w.is_empty())
}
fn choose(ui: &mut Ui, sheet: &Sheet) -> Option<String> {
    let mut out = None;
    let stay = MenuConfig::new().close_behavior(PopupCloseBehavior::CloseOnClickOutside);
    let (button, _) = MenuButton::new(RichText::new(icons::CROSSHAIR).size(12.5)).config(stay).ui(ui, |ui| {
        let id = ui.scope_id().with("search");
        let mut search: String = ui.data(|d| d.get_temp(id)).unwrap_or_default();
        theme::widgets::search(ui, &mut search, "Search the objects");
        let low = search.to_lowercase();
        ui.data_mut(|d| d.insert_temp(id, search));
        let all = &sheet.all;
        let fits = |i: &usize| all.is_named(*i) && all.path(*i).to_lowercase().contains(&low);
        let hits: Vec<usize> = (0..all.len()).filter(|i| !sheet.at.contains(i)).filter(fits).collect();
        ScrollArea::vertical().max_height(320.0).show_rows(ui, 20.0, hits.len(), |ui, rows| {
            for i in &hits[rows] {
                if ui.selectable_label(false, all.path(*i)).clicked() {
                    out = Some(all.word(sheet.at[0], *i));
                    ui.close();
                }
            }
        });
    });
    button.named(egui::Role::Button, "Take an object of the scene");
    button.on_hover_text("Take an object of the scene, or drag one here from the tree");
    out
}
pub fn one(ui: &mut Ui, cx: &mut Cx, sheet: &Sheet, now: &str, same: bool) -> Option<String> {
    let mut out = None;
    let known = now.is_empty() || !same || sheet.all.named(sheet.at[0], now).is_some();
    let dropped = target(ui, cx, sheet, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            ui.spacing_mut().button_padding.x = 4.0;
            let w = ui.available_width() - if known { 25.0 } else { 43.0 };
            ui.allocate_ui(vec2(w, ROW), |ui| out = text::line(ui, now, same));
            if !known {
                let mark = ui.label(RichText::new(icons::WARNING).size(12.5).color(theme::bad()));
                mark.on_hover_text(format!("There is no object '{now}'"));
            }
            out = out.take().or_else(|| choose(ui, sheet));
        });
    });
    dropped.and_then(|w| w.into_iter().next()).or(out)
}
pub fn many(ui: &mut Ui, cx: &mut Cx, sheet: &Sheet, now: &Value, same: bool) -> Option<Value> {
    let have: Vec<String> = match now {
        Value::Array(all) => all.iter().filter_map(|v| v.as_str().map(String::from)).collect(),
        Value::String(one) => vec![one.clone()],
        _ => vec![],
    };
    let mut out = None;
    let more = |new: Vec<String>| {
        let mut all = have.clone();
        new.into_iter().for_each(|n| {
            if !all.contains(&n) {
                all.push(n)
            }
        });
        Value::from(all)
    };
    let dropped = target(ui, cx, sheet, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            ui.spacing_mut().button_padding.x = 4.0;
            let w = ui.available_width() - 25.0;
            ui.allocate_ui(vec2(w, ROW), |ui| {
                let typed = text::line(ui, &have.join(", "), same);
                out = typed.map(|t| t.split(',').map(str::trim).filter(|w| !w.is_empty()).collect::<Value>());
            });
            out = out.take().or_else(|| choose(ui, sheet).map(|n| more(vec![n])));
        });
    });
    dropped.map(more).or(out)
}
