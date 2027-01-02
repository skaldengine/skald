use super::{
    deeds,
    fields::{Row, plain, row},
};
use crate::{
    editor::Cx,
    named::Named,
    theme::{self, icons, widgets},
};
use egui::{Align, Layout, RichText, Ui};
use skald_edit::json;
use skald_screen::{Is, Screen};
use toml::{Table, Value};

const SAMPLES: &str = "Sample values";
pub const PREVIEW: &str = "preview.";
const HELP: &str = "What the script would give. Only the editor and the tests use it";

pub fn ui(ui: &mut Ui, cx: &mut Cx, s: &Screen) {
    let all = s.samples(true);
    if all.is_empty() {
        return;
    }
    ui.add_space(6.0);
    if !widgets::section(ui, SAMPLES, icons::DATABASE, true, |_| {}) {
        return;
    }
    let written = s.preview.is_some();
    for (name, value) in &all {
        match value.as_array().filter(|all| !all.is_empty()) {
            Some(rows) => list(ui, cx, name, rows, written),
            None => row(ui, cx, "/", name, &sample(name.clone(), Some(value), value, written)),
        }
    }
}
fn sample(key: String, own: Option<&Value>, like: &Value, written: bool) -> Row {
    let is = if like.is_bool() { Is::Flag } else { Is::Number };
    let usual = plain(own.cloned());
    Row { key: format!("{PREVIEW}{key}"), is, help: HELP, own: usual.clone().filter(|_| written), usual }
}
fn keys(rows: &[Value]) -> Table {
    let mut all = Table::new();
    for (key, value) in rows.iter().filter_map(Value::as_table).flatten() {
        all.entry(key).or_insert_with(|| value.clone());
    }
    all
}
fn head(ui: &mut Ui, title: &str, count: usize, sign: &str, tip: Option<String>) -> bool {
    let mut pressed = false;
    ui.horizontal(|ui| {
        ui.label(theme::strong(title).size(12.0).color(theme::text()));
        if count > 0 {
            ui.label(RichText::new(format!("{count} entries")).size(11.0).color(theme::faint()));
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            pressed = tip.is_some_and(|tip| widgets::mini(ui, sign, &tip).clicked());
        });
    });
    pressed
}
fn list(ui: &mut Ui, cx: &mut Cx, name: &str, rows: &[Value], written: bool) {
    let known = keys(rows);
    ui.add_space(4.0);
    if head(ui, name, rows.len(), icons::PLUS, Some(format!("Add an entry to {name}  (a copy of the last one)"))) {
        let new = plain(rows.last().cloned()).unwrap_or_else(|| json!({}));
        deeds::set(cx, "/", &format!("{PREVIEW}{name}.{}", rows.len()), Some(new));
    }
    for (i, one) in rows.iter().enumerate() {
        let (title, path) = (format!("{name} {}", i + 1), format!("{name}.{i}"));
        ui.push_id((name, i), |ui| {
            ui.named(egui::Role::Group, &title);
            let tip = (rows.len() > 1).then(|| format!("Take {title} away"));
            let Some(own) = one.as_table() else {
                return row(ui, cx, "/", &title, &sample(path, Some(one), one, written));
            };
            if head(ui, &title, 0, icons::TRASH, tip) {
                deeds::set(cx, "/", &format!("{PREVIEW}{path}"), None);
            }
            for (key, like) in &known {
                row(ui, cx, "/", key, &sample(format!("{path}.{key}"), own.get(key), like, written));
            }
        });
    }
}

#[test]
fn an_entry_offers_what_the_others_have() {
    let rows: Table = "a = [{ title = \"Rope\" }, { title = \"Key\", locked = true }]".parse().unwrap();
    let all = keys(rows["a"].as_array().unwrap());
    assert!(all.len() == 2 && all.contains_key("title"));
    let lacks = sample("a.0.locked".into(), None, &all["locked"], true);
    assert!(matches!(lacks.is, Is::Flag) && lacks.own.is_none() && lacks.usual.is_none());
}
