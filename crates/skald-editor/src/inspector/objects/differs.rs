use super::sheet::Sheet;
use crate::{
    editor::Cx,
    edits::objects::run,
    inspector::form::short,
    named::Named,
    theme::{self, icons},
};
use egui::{Button, RichText, ScrollArea, Ui};
use skald_edit::{Value, json};

fn word<'v>(change: &'v Value, key: &str) -> Option<&'v str> {
    change.get(key).and_then(Value::as_str)
}
fn told(change: &Value) -> String {
    let path = word(change, "path").unwrap_or("/");
    match word(change, "key") {
        Some(key) => {
            let of = |k: &str| short(change.get(k).unwrap_or(&Value::Null));
            format!("{path}  {key}: {} ({})", of("own"), of("prefab"))
        }
        None if change.get("added").is_some() => format!("{path}  is added"),
        None => format!("{path}  is left out"),
    }
}
pub fn ui(ui: &mut Ui, cx: &mut Cx, sheet: &Sheet) {
    let n = sheet.changes.len();
    if n == 0 {
        return;
    }
    let mut act: Option<(&str, Option<&Value>)> = None;
    ui.separator();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.spacing_mut().button_padding.x = 5.0;
        let title = if n == 1 { "1 difference".to_string() } else { format!("{n} differences") };
        let list = ui.menu_button(RichText::new(format!("{title}  {}", icons::CARET_UP)).size(12.0), |ui| {
            ui.set_min_width(320.0);
            ScrollArea::vertical().max_height(320.0).min_scrolled_height(320.0).show(ui, |ui| {
                for change in &sheet.changes {
                    ui.horizontal(|ui| {
                        if !is_out(change) && ui.small_button("Apply").clicked() {
                            act = Some(("prefab.apply", Some(change)));
                        }
                        if ui.small_button("Take back").clicked() {
                            act = Some(("prefab.revert", Some(change)));
                        }
                        ui.label(RichText::new(told(change)).size(12.0));
                    });
                }
            });
            if act.is_some() {
                ui.close();
            }
        });
        list.response.named(egui::Role::Button, &title);
        list.response.on_hover_text("What this copy has other than its prefab");
        let button = |text: &str| Button::new(RichText::new(text).size(12.0).color(theme::bright()));
        let apply = ui.add(button("Apply all")).on_hover_text("The prefab gets them, and with it every copy");
        if apply.clicked() {
            act = Some(("prefab.apply", None));
        }
        if ui.add(button("Take all back")).on_hover_text("This copy is as its prefab again").clicked() {
            act = Some(("prefab.revert", None));
        }
    });
    if let Some((name, change)) = act {
        go(cx, sheet, name, change);
    }
}
fn go(cx: &mut Cx, sheet: &Sheet, name: &str, change: Option<&Value>) {
    if let Some(path) = change.filter(|c| is_out(c)).and_then(|c| word(c, "path")) {
        return bring_back(cx, sheet, path);
    }
    let p = &mut cx.ed.docs.p;
    let mut more = json!({});
    if let Some(key) = change.and_then(|c| word(c, "key")) {
        more["key"] = key.into();
    }
    let at = change.and_then(|c| sheet.all.at(word(c, "path")?));
    let part = at.and_then(|i| p.object_item(&sheet.all, i));
    let done = match part {
        Some(part) => run(p, name, &[part], more),
        None => run(p, name, &sheet.items, more),
    };
    cx.ed.told(done);
}
fn is_out(change: &Value) -> bool {
    change.get("left_out").is_some()
}
fn bring_back(cx: &mut Cx, sheet: &Sheet, path: &str) {
    let Some(copy) = sheet.all.instance(sheet.at[0]) else { return };
    let Some(id) = sheet.all.own(copy) else { return };
    let part = path.strip_prefix(sheet.all.path(copy)).unwrap_or(path).trim_start_matches('/').to_string();
    cx.ed.edit(&format!("Bring back {path}"), |p| {
        let old = p.get(id, "without").unwrap_or_default();
        let all: Vec<Value> = match old {
            Value::Array(all) => all.into_iter().filter(|w| *w != part.as_str()).collect(),
            _ => vec![],
        };
        if all.is_empty() { p.unset(id, "without") } else { p.set(id, "without", all.into()) }
    });
}
