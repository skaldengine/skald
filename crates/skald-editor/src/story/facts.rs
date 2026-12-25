//! Tatsachen als Tabelle: Wert zu Beginn, Wert im laufenden Spiel, Notiz, und wo sie vorkommen.
use super::live;
use crate::named::Named;
use crate::{
    editor::Cx,
    inspector::text,
    prompt::Prompt,
    theme::{self, ROW, icons, widgets},
};
use egui::{Align2, DragValue, FontId, Rect, RichText, ScrollArea, Sense, Ui, UiBuilder, vec2};
use serde_json::Value;
use skald_edit::{Project, ThingId, json};
use std::path::Path;

pub const FILE: &str = "facts.toml";

#[derive(Clone, Debug, PartialEq)]
pub struct Fact {
    /// `mara.trust`
    pub name: String,
    pub thing: ThingId,
    /// Weg im Ding: `trust`
    path: String,
    pub value: Value,
    note: String,
    range: [Option<f64>; 2],
    /// Als `{ value = …, note = … }` geschrieben
    table: bool,
}
pub fn all(p: &Project) -> Vec<Fact> {
    let mut out = vec![];
    for i in p.list(FILE) {
        if let Some(v) = p.values(i.id) {
            walk(i.id, &i.key, "", v, &mut out);
        }
    }
    out
}
fn walk(thing: ThingId, over: &str, path: &str, v: &Value, out: &mut Vec<Fact>) {
    let join = |a: &str, b: &str| if a.is_empty() || b.is_empty() { format!("{a}{b}") } else { format!("{a}.{b}") };
    let full = v.as_object().filter(|o| o.contains_key("value"));
    match v.as_object() {
        Some(o) if full.is_none() => o.iter().for_each(|(k, v)| walk(thing, over, &join(path, k), v, out)),
        _ => out.push(Fact {
            name: join(over, path),
            thing,
            path: path.into(),
            value: full.map_or(v, |o| &o["value"]).clone(),
            note: v["note"].as_str().unwrap_or_default().into(),
            range: [v["min"].as_f64(), v["max"].as_f64()],
            table: full.is_some(),
        }),
    }
}
/// Neue Tatsache `gruppe.name`, zu Beginn falsch
pub fn create(cx: &mut Cx, name: &str) {
    let name = name.trim().replace([' ', '-'], "_");
    let ok = |c: char| c.is_alphanumeric() || c == '_' || c == '.';
    if name.is_empty() || !name.chars().all(ok) || name.split('.').any(str::is_empty) {
        let e = "A fact is called like gate_open or mara.met, with letters, digits and _";
        return cx.ed.toasts.add(crate::toast::Tone::Bad, e);
    }
    cx.ed.edit(&format!("New fact {name}"), |p| {
        p.open_or_create(FILE)?;
        let Some((group, own)) = name.split_once('.') else {
            let root = p.root(FILE).unwrap();
            return p.set(root, &name, json!(false));
        };
        match p.table(FILE, group) {
            Some(t) => p.set(t, own, json!(false)),
            None => {
                let t = p.add_table(FILE, group, false, json!({}))?;
                p.set(t, own, json!(false))
            }
        }
    });
    cx.ed.story.find = name;
}

pub fn ui(ui: &mut Ui, cx: &mut Cx) {
    if cx.ed.docs.p.open(FILE).is_err() {
        widgets::empty(
            ui,
            icons::CHECK_SQUARE,
            "No facts yet",
            "A fact is something that is true or not in the story: a gate is open, someone has been met. Conversations, quests and scripts ask for it.",
        );
        return;
    }
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.add_space(6.0);
        ui.allocate_ui(vec2(240.0, 24.0), |ui| widgets::search(ui, &mut cx.ed.story.find, "Find a fact"));
        if widgets::mini(ui, icons::PLUS, "New fact").clicked() {
            cx.ed.run("story.fact");
        }
        if cx.ed.play.on() {
            let t = "The green column is the running game. Changing it does not change the file";
            ui.label(RichText::new(t).size(11.5).color(theme::WEAK));
        }
    });
    ui.add_space(3.0);
    let want = cx.ed.story.find.to_lowercase();
    let rows: Vec<Fact> = all(&cx.ed.docs.p)
        .into_iter()
        .filter(|f| want.is_empty() || format!("{} {}", f.name, f.note).to_lowercase().contains(&want))
        .collect();
    ScrollArea::vertical().auto_shrink(false).show_rows(ui, ROW + 3.0, rows.len(), |ui, seen| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for i in seen {
            row(ui, cx, &rows[i], i);
        }
    });
}
fn row(ui: &mut Ui, cx: &mut Cx, f: &Fact, nr: usize) {
    let (all, back) = ui.allocate_exact_size(vec2(ui.available_width(), ROW + 3.0), Sense::click());
    back.named(egui::Role::Row, &f.name);
    if nr % 2 == 1 {
        ui.painter().rect_filled(all, 0.0, theme::STRIPE);
    }
    let play = cx.ed.play.on();
    let w = all.width();
    let name = (w * 0.27).clamp(110.0, 260.0);
    let cell = |from: f32, wide: f32| Rect::from_min_size(all.min + vec2(from, 1.5), vec2(wide, ROW));
    let now = cx.ed.story.now.facts.get(&f.name).cloned();
    let changed = now.as_ref().is_some_and(|v| *v != f.value);
    let ink = if changed { theme::GOOD } else { theme::BRIGHT };
    let t = widgets::cut(ui, &f.name, 12.5, ink, name - 16.0);
    ui.painter().galley(all.left_center() + vec2(12.0, -t.size().y / 2.0), t, ink);
    let value = 130.0;
    ui.push_id(&f.name, |ui| {
        if let Some(v) = field(ui, cell(name, value), "start", f, &f.value) {
            let path = if f.table { format!("{}.value", f.path) } else { f.path.clone() };
            cx.ed.step(ui.ctx(), &format!("Set {}", f.name), |p| p.set(f.thing, &path, v));
        }
        let mut at = name + value + 10.0;
        if play {
            let r = cell(at, value);
            match now {
                Some(v) => {
                    ui.painter().rect_filled(r.with_max_x(r.left() + 2.0), 1.0, theme::GOOD);
                    if let Some(v) = field(ui, r.with_min_x(r.left() + 7.0), "now", f, &v) {
                        live::set(cx, &f.name, &v);
                    }
                }
                None => {
                    ui.painter().text(r.left_center(), Align2::LEFT_CENTER, "–", FontId::default(), theme::FAINT);
                }
            }
            at += value + 10.0;
        }
        let r = cell(at, w - at - 34.0);
        ui.scope_builder(UiBuilder::new().max_rect(r).id_salt("note"), |ui| {
            if let Some(t) = text::line(ui, &f.note, true) {
                cx.ed.edit(&format!("Note on {}", f.name), |p| match f.table {
                    true => p.set(f.thing, &format!("{}.note", f.path), json!(t)),
                    false => p.set(f.thing, &f.path, json!({ "value": f.value, "note": t })),
                });
            }
        });
        ui.scope_builder(UiBuilder::new().max_rect(cell(w - 30.0, 26.0)), |ui| {
            let b = widgets::mini(ui, icons::MAGNIFYING_GLASS, "Where it is used");
            egui::Popup::menu(&b).show(|ui| uses(ui, cx, &f.name));
        });
    });
    back.context_menu(|ui| {
        if ui.button("Copy the name").clicked() {
            ui.ctx().copy_text(f.name.clone());
            ui.close();
        }
        if ui.button("Delete").clicked() {
            cx.ed.edit(&format!("Delete fact {}", f.name), |p| p.unset(f.thing, &f.path));
            ui.close();
        }
    });
}
fn field(ui: &mut Ui, r: Rect, salt: &str, f: &Fact, v: &Value) -> Option<Value> {
    ui.scope_builder(UiBuilder::new().max_rect(r).id_salt(salt), |ui| match v {
        Value::Bool(b) => {
            let mut on = *b;
            let t =
                RichText::new(if on { "true" } else { "false" }).color(if on { theme::BRIGHT } else { theme::WEAK });
            ui.checkbox(&mut on, t).changed().then(|| json!(on))
        }
        Value::Number(n) => {
            let mut x = n.as_f64().unwrap_or(0.0);
            let whole = n.is_i64() || n.is_u64();
            let d = DragValue::new(&mut x).speed(if whole { 0.1 } else { 0.01 });
            let d = d.range(f.range[0].unwrap_or(f64::MIN)..=f.range[1].unwrap_or(f64::MAX));
            let d = d.clamp_existing_to_range(false);
            let d = if whole { d.max_decimals(0) } else { d.max_decimals(3) };
            let hit = ui.add_sized(vec2(70.0, ROW - 2.0), d).changed();
            hit.then(|| if whole { json!(x.round() as i64) } else { json!((x * 1e3).round() / 1e3) })
        }
        v => text::line(ui, v.as_str().unwrap_or_default(), true).map(Value::from),
    })
    .inner
}
/// Datei, Zeile, Text
type Use = (String, usize, String);
/// Erst beim Öffnen gesucht, danach merkt es sich das Menü
fn uses(ui: &mut Ui, cx: &mut Cx, name: &str) {
    let id = ui.scope_id().with("uses");
    let known: Option<std::sync::Arc<Vec<Use>>> = ui.data(|d| d.get_temp(id));
    let all = known.unwrap_or_else(|| {
        let v = std::sync::Arc::new(search(cx.ed.docs.p.game(), name));
        ui.data_mut(|d| d.insert_temp(id, v.clone()));
        v
    });
    ui.set_min_width(320.0);
    if all.is_empty() {
        ui.weak(format!("Nothing uses {name} yet"));
    }
    ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
        for (file, line, text) in all.iter() {
            let t = format!("{file}:{line}   {}", text.chars().take(60).collect::<String>());
            if ui.button(RichText::new(t).size(12.0)).clicked() {
                crate::code::go(cx, &format!("{file}:{line}"));
                ui.close();
            }
        }
    });
}
fn search(game: &Path, name: &str) -> Vec<Use> {
    let mut out = vec![];
    for dir in ["dialogue", "quests", "scripts", "scenes", "cutscenes", "codex", "bots"] {
        for p in skald_core::files::walk(game.join(dir)) {
            let Ok(t) = std::fs::read_to_string(&p) else { continue };
            let file = p.strip_prefix(game).unwrap_or(&p).to_string_lossy().replace('\\', "/");
            let hits = t.lines().enumerate().filter(|l| whole(l.1, name));
            out.extend(hits.map(|(i, l)| (file.clone(), i + 1, l.trim().to_string())));
        }
    }
    out
}
/// `mara.met` steckt nicht in `mara.metal`
fn whole(line: &str, name: &str) -> bool {
    let part = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    line.match_indices(name)
        .any(|(k, _)| !part(line[..k].chars().next_back()) && !part(line[k + name.len()..].chars().next()))
}
pub fn ask() -> Prompt {
    Prompt::new("New fact", "For example gate_open, or mara.met. It starts as false", "", create)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_way_to_write_a_fact() {
        let v = json!({"met": false, "trust": {"value": 2, "min": -3, "note": "n"}, "deep": {"x": "a"}});
        let mut f = vec![];
        walk(ThingId(1), "mara", "", &v, &mut f);
        let all: Vec<_> = f.iter().map(|f| (f.name.as_str(), f.path.as_str(), f.table)).collect();
        assert_eq!(all, [("mara.deep.x", "deep.x", false), ("mara.met", "met", false), ("mara.trust", "trust", true)]);
        assert_eq!((f[2].value.clone(), f[2].range), (json!(2), [Some(-3.0), None]));
        assert!(whole("if mara.met and x", "mara.met") && !whole("mara.metal", "mara.met"));
    }
}
