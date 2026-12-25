//! Was man mit Dateien und Tabellen tut: anlegen, umbenennen, verdoppeln, verschieben, löschen.
use super::{
    figure, kinds,
    list::{self, Entry, full, quoted},
    said, tiles, words,
};
use crate::{
    editor::Cx,
    inspector::value::typed,
    prompt::Prompt,
    theme::{icons, widgets},
    toast::Tone,
};
use anyhow::{Context, Result, ensure};
use egui::Ui;
use skald_edit::{Info, Project, ThingId, Value, json};

/// Steht das Stück in doppelten Klammern? `[[pair."boot/stone"]]` ist nur eine Tabelle voller Listen
pub fn is_list(p: &Project, id: ThingId) -> bool {
    let t = p.source(id).unwrap_or_default();
    let head = t.lines().find(|l| said::header(l).is_some()).map(str::trim).unwrap_or_default();
    head.starts_with("[[") && said::header(head).is_some_and(|h| list::rest(h).is_empty())
}
/// `characters/wolf`
pub fn create(cx: &mut Cx, name: &str) {
    let name = name.trim().trim_end_matches(".toml").replace('\\', "/").replace(' ', "_");
    let good = |c: char| c.is_alphanumeric() || "_-/".contains(c);
    if name.is_empty() || !name.chars().all(good) || name.split('/').any(str::is_empty) {
        let e = "A file is called like characters/wolf, with letters, digits, _ and -";
        return cx.ed.toasts.add(Tone::Bad, e);
    }
    let file = format!("{name}.toml");
    if cx.ed.edit(&format!("New file {file}"), |p| p.create(&file)).is_some() {
        cx.ed.data.files = None;
        cx.ed.open_data(&file);
    }
}
/// Knopf mit allem, was in dieser Datei stehen darf
pub fn add(ui: &mut Ui, cx: &mut Cx, kind: &'static kinds::Kind) {
    let file = cx.ed.data.file.clone();
    let menu = ui.menu_button(icons::PLUS, |ui| {
        ui.set_min_width(170.0);
        for p in kind.parts.iter().filter(|p| !p.shape.is_empty()) {
            let key = p.shape.trim_matches(['[', ']']);
            let (named, list) = (key.ends_with('*'), p.shape.starts_with("[["));
            if !named && !list && cx.ed.docs.p.table(&file, key).is_some() {
                continue;
            }
            let title = match key.trim_end_matches(['*', '.']) {
                "" => "New entry …".to_string(),
                k if named => format!("New {k} …"),
                k => k.into(),
            };
            if ui.button(title).clicked() {
                ui.close();
                if named {
                    cx.ed.data.asked = key;
                    let hint = "Letters, digits and _. Other files and scripts use this name";
                    cx.ed.prompt = Some(Prompt::new("What is it called?", hint, "", add_named));
                } else {
                    insert(cx, key, list, first(p.at, ""));
                }
            }
        }
        if ui.button("Table of your own …").clicked() {
            ui.close();
            let hint = "waves, or enemy.wolf. In double brackets it is one of a list: [[wave]]";
            cx.ed.prompt = Some(Prompt::new("New table", hint, "", |cx, t| {
                let t = t.trim();
                insert(cx, t.trim_matches(['[', ']']), t.starts_with("[["), json!({}));
            }));
        }
    });
    crate::named::Named::named(&menu.response, egui::Role::Button, "Add to this file");
    menu.response.on_hover_text("Add to this file");
}
fn add_named(cx: &mut Cx, name: &str) {
    let (key, name) = (cx.ed.data.asked, name.trim());
    let part = kinds::of(&cx.ed.data.file).parts.iter().find(|p| p.shape.trim_matches(['[', ']']) == key);
    if !name.is_empty() {
        let (p, file) = (&cx.ed.docs.p, &cx.ed.data.file);
        let own = figure::begin(p, file, key).or_else(|| tiles::begin(p, file, key));
        let v = own.unwrap_or_else(|| first(part.map_or("", |p| p.at), name));
        insert(cx, &full(key.trim_end_matches(['*', '.']), &quoted(name)), false, v);
    }
}
/// Eine neue Tabelle beginnt mit dem, woran man sie erkennt, oder mit ihrem ersten Wert
fn first(at: &str, name: &str) -> Value {
    let all = words::table(at);
    let mut v = json!({});
    for w in all.iter().filter(|w| ["name", "id", "key", "title"].contains(&w.key.as_str())) {
        if w.need || w.default == "" && !name.is_empty() {
            v[&w.key] = json!(if name.is_empty() { "new" } else { name });
        }
    }
    // Eine Art muss dastehen, welche, wählt man danach
    all.iter().filter(|w| w.need && !w.choice.is_empty()).for_each(|w| v[&w.key] = json!(w.choice[0]));
    let empty = v.as_object().is_some_and(|o| o.is_empty());
    if let Some(w) = all.iter().find(|w| empty && !w.default.is_null()) {
        v[&w.key] = w.default.clone();
    }
    v
}
fn insert(cx: &mut Cx, key: &str, list: bool, v: Value) {
    let file = cx.ed.data.file.clone();
    let below = list::rest(key).to_string();
    if let Some(id) = cx.ed.edit(&format!("Add {key}"), |p| put(p, &file, key, list, v)) {
        cx.ed.data.pick = Some((id, below));
    }
}
/// Eine neue Tabelle `[key]`. `[bus.*]` kommt zu den anderen `[bus.…]`
pub fn put(p: &mut Project, file: &str, key: &str, list: bool, v: Value) -> Result<ThingId> {
    ensure!(!key.is_empty(), "a table needs a name");
    let below = list::rest(key);
    let first = key.strip_suffix(below).unwrap_or(key).trim_end_matches('.').trim_matches('"');
    let Some(t) = p.table(file, first).filter(|_| !below.is_empty()) else {
        return p.add_table(file, key, list, v);
    };
    ensure!(p.get(t, below).is_none(), "{key} already exists");
    let old = p.source(t).unwrap_or_default();
    let gap = if old.ends_with('\n') { "" } else { "\n" };
    // Als Text, damit es wie die anderen eine eigene Überschrift bekommt
    p.set_source(t, &format!("{old}{gap}[{key}]\n"))?;
    let all = v.as_object().into_iter().flatten();
    all.into_iter().try_for_each(|(k, v)| p.set(t, &full(below, &quoted(k)), v.clone()))?;
    Ok(t)
}
/// Verdoppeln, umbenennen, verschieben, löschen. Die Leiste füllt sich von rechts
pub fn tools(ui: &mut Ui, cx: &mut Cx, all: &[Entry], e: &Entry, i: &Info) {
    if i.key.is_empty() {
        return;
    }
    if widgets::mini(ui, icons::TRASH, "Delete this table").clicked() {
        let done = cx.ed.edit(&format!("Delete {}", e.title), |p| match e.at.as_str() {
            "" => p.delete(&[i.id.into()]),
            at => p.unset(i.id, at),
        });
        if done.is_some() {
            cx.ed.data.pick = None;
        }
    }
    if widgets::mini(ui, icons::COPY, "Another one like this").clicked() {
        twice(cx, e, i);
    }
    if !e.list {
        if widgets::mini(ui, icons::TEXTBOX, "Rename this table").clicked() {
            let hint = "Files and scripts that use the old name have to change too";
            cx.ed.prompt = Some(Prompt::new("Rename the table", hint, &e.title, rename));
        }
        return;
    }
    let same: Vec<ThingId> = all.iter().filter(|o| o.list && o.group == e.group).map(|o| o.id).collect();
    let at = same.iter().position(|o| *o == e.id).unwrap_or(0);
    let mut to = None;
    if at + 1 < same.len() && widgets::mini(ui, icons::ARROW_DOWN, "Later").clicked() {
        to = Some((e.id, same[at + 1]));
    }
    // Nach vorn heißt: Der davor kommt dahinter
    if at > 0 && widgets::mini(ui, icons::ARROW_UP, "Earlier").clicked() {
        to = Some((same[at - 1], e.id));
    }
    if let Some((what, after)) = to {
        cx.ed.edit(&format!("Move {}", e.title), |p| p.move_to(&[what], &i.file, Some(after)));
    }
}
fn twice(cx: &mut Cx, e: &Entry, i: &Info) {
    if e.list {
        let done = cx.ed.edit(&format!("Duplicate {}", e.title), |p| p.duplicate(&[i.id.into()]));
        if let Some(new) = done.and_then(|v| v.first().map(|i| i.thing)) {
            cx.ed.data.pick = Some((new, String::new()));
        }
        return;
    }
    let p = &cx.ed.docs.p;
    let plain = e.title.trim_end_matches(|c: char| c.is_ascii_digit());
    let key = |n: u32| {
        let own = quoted(&format!("{plain}{n}"));
        if e.at.is_empty() { own } else { full(&i.key, &own) }
    };
    let free = |k: &String| match list::rest(k) {
        "" => p.table(&i.file, k.trim_matches('"')).is_none(),
        r => p.get(i.id, r).is_none(),
    };
    let v = values(p, e);
    if let Some(k) = (2..999).map(key).find(free) {
        insert(cx, &k, false, v);
    }
}
fn values(p: &Project, e: &Entry) -> Value {
    let v = if e.at.is_empty() { p.values(e.id).cloned() } else { p.get(e.id, &e.at) };
    v.unwrap_or_default()
}
fn rename(cx: &mut Cx, to: &str) {
    let Some((id, at)) = cx.ed.data.pick.clone() else { return };
    let to = quoted(to.trim());
    let done = cx.ed.edit("Rename a table", |p| {
        let i = p.info(id).context("the table is gone")?;
        let whole = at.is_empty();
        let name = |k: &str| if whole { k.to_string() } else { full(&i.key, k) };
        let (old, new) = (name(if whole { &i.key } else { &at }), name(&to));
        if old == new {
            return Ok(());
        }
        let taken = if whole { p.table(&i.file, to.trim_matches('"')).is_some() } else { p.get(id, &to).is_some() };
        ensure!(!taken, "{to} already exists");
        headers(p, id, &old, &new)?;
        if !whole && p.get(id, &to).is_none() {
            // Es steht als `music = { … }` in der Tabelle
            let v = p.get(id, &at).context("the table is gone")?;
            p.set(id, &to, v)?;
            p.unset(id, &at)?;
        }
        Ok(())
    });
    if done.is_some() && !at.is_empty() {
        cx.ed.data.pick = Some((id, to));
    }
}
/// Überschriften `[old]` und `[old.…]` heißen danach `new`
fn headers(p: &mut Project, id: ThingId, old: &str, new: &str) -> Result<()> {
    let text = p.source(id).unwrap_or_default();
    let line = |l: &str| match said::header(l) {
        Some(h) if h == old || h.strip_prefix(old).is_some_and(|r| r.starts_with('.')) => {
            l.replacen(h, &format!("{new}{}", &h[old.len()..]), 1)
        }
        _ => l.into(),
    };
    p.set_source(id, &text.split_inclusive('\n').map(line).collect::<String>())
}
/// `speed = 4.5` in die offene Tabelle
pub fn value(cx: &mut Cx, t: &str) {
    let Some((id, at)) = cx.ed.data.pick.clone() else { return };
    let (k, v) = t.split_once('=').unwrap_or((t, "0"));
    let k = full(&at, k.trim());
    cx.ed.edit(&format!("Add {k}"), |p| {
        ensure!(p.get(id, &k).is_none(), "{k} is already there");
        p.set(id, &k, typed(v.trim()))
    });
}
/// Je Liste von Tabellen ein Knopf für einen Eintrag mehr. Er beginnt wie der letzte
pub fn lists(ui: &mut Ui, cx: &mut Cx, e: &Entry) {
    let v = values(&cx.ed.docs.p, e);
    let table = |v: &Value| v.as_array().is_some_and(|a| !a.is_empty() && a.iter().all(|v| v.is_object()));
    let below = v.as_object().into_iter().flatten().map(|(k, v)| (full(&e.at, &quoted(k)), v));
    let all: Vec<(String, &Value)> = [(e.at.clone(), &v)].into_iter().chain(below).filter(|l| table(l.1)).collect();
    let mut new = None;
    ui.horizontal_wrapped(|ui| {
        for (k, v) in &all {
            let a = v.as_array().unwrap();
            let name = crate::inspector::names::plain(k);
            let tip = "One more, with the values of the last one";
            if ui.button(format!("{}  {name}", icons::PLUS)).on_hover_text(tip).clicked() {
                new = Some((k.clone(), a.len(), a[a.len() - 1].clone()));
            }
        }
    });
    if let Some((k, n, v)) = new {
        cx.ed.edit(&format!("Add to {k}"), |p| p.insert_table(e.id, &k, n, v));
    }
}
/// Dieselbe Datei in dem Bereich, der für sie gemacht ist
pub fn elsewhere(cx: &mut Cx, own: &str, file: &str, e: &Entry) {
    let ed = &mut *cx.ed;
    match own {
        "sequence" => ed.open_cut(file),
        "material" => ed.open_material(&e.title),
        "effects" => ed.open_effect(file.trim_start_matches("effects/").trim_end_matches(".toml")),
        _ if ed.open_story(file) || ed.open_moves(file) || ed.open_clips(file) => {}
        _ if ed.open_tiles(file, &e.title) || ed.open_figure(file, &e.group, &e.title) => {}
        _ => ed.show.push(own.into()),
    }
}
