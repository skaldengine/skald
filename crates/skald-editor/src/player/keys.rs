//! Handlungen und ihre Tasten. Eingebaute stehen erst in `input.toml`, wenn das Spiel etwas an ihnen ändert.
use super::{
    halves,
    listen::{Heard, Listen, all, heard},
    word,
};
use crate::named::Named;
use crate::{
    editor::Cx,
    fuzzy,
    inspector::{form, hints::Hint, schema::row},
    theme::{self, ROW, icons, widgets},
    toast::Tone,
};
use anyhow::Result;
use egui::{Button, Popup, PopupCloseBehavior, RichText, ScrollArea, Sense, Ui, UiBuilder, vec2};
use serde_json::{Value, json};
use skald_core::{
    input::{Action, Actions, Device, button},
    settings::Settings,
};
use skald_edit::{Project, ThingId};

pub const FILE: &str = "input.toml";

pub fn create(cx: &mut Cx, name: &str) {
    let name = name.trim().to_lowercase().replace([' ', '-'], "_");
    let known = Actions::builtin().get(&name).is_some() || entry(&cx.ed.docs.p, &name).is_some();
    let ok = name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if known || !ok {
        let e = if known { "This action exists already" } else { "An action is called like open_glider" };
        return cx.ed.toasts.add(Tone::Bad, e);
    }
    let v = json!({ "name": name, "label": super::label(&name), "group": "world", "keys": [] });
    cx.ed.edit(&format!("New action {name}"), |p| {
        p.open_or_create(FILE)?;
        p.add_table(FILE, "action", true, v)
    });
    let k = &mut cx.ed.player;
    (k.options, k.pick, k.find, k.reveal) = (false, name, String::new(), true);
    cx.ed.show.push("player".into());
}
/// Eintrag dieser Handlung in der Datei des Spiels
fn entry(p: &Project, name: &str) -> Option<ThingId> {
    let own = p.list(FILE).into_iter().filter(|i| i.key == "action");
    own.map(|i| i.id).find(|i| p.values(*i).is_some_and(|v| v["name"] == name))
}
/// Einen Wert ändern, notfalls mit einem neuen Eintrag
fn set(p: &mut Project, name: &str, key: &str, v: Value) -> Result<()> {
    match entry(p, name) {
        Some(i) => p.set(i, key, v),
        None => {
            p.open_or_create(FILE)?;
            p.add_table(FILE, "action", true, json!({ "name": name, key: v })).map(drop)
        }
    }
}

pub fn ui(ui: &mut Ui, cx: &mut Cx, s: &Settings) {
    let a = &s.actions;
    catch(ui, cx, a);
    let (left, right) = halves(ui, a.get(&cx.ed.player.pick).is_some());
    ui.scope_builder(UiBuilder::new().max_rect(left), |ui| list(ui, cx, a));
    if let Some(one) = a.get(&cx.ed.player.pick) {
        ui.scope_builder(UiBuilder::new().max_rect(right), |ui| details(ui, cx, one));
    }
}
/// Die Taste, auf die gewartet wird
fn catch(ui: &Ui, cx: &mut Cx, a: &Actions) {
    // Solange gewartet wird, gehören alle Tasten hierher und nicht den Befehlen des Editors
    cx.ed.keys.quiet = cx.ed.player.listen.is_some();
    let Some(l) = cx.ed.player.listen.clone() else { return };
    let over = ui.input(|i| i.pointer.latest_pos()).is_some_and(|p| ui.max_rect().contains(p));
    let Some(h) = heard(ui.ctx(), over && !Popup::is_any_open(ui.ctx())) else { return };
    cx.ed.player.listen = None;
    if let (Heard::Key(k), Some(one)) = (h, a.get(&l.action)) {
        put(cx, one, &l, Some(k));
    }
    Popup::close_all(ui.ctx());
}
fn put(cx: &mut Cx, a: &Action, l: &Listen, key: Option<String>) {
    let mut v = a.on(l.device).to_vec();
    match key {
        Some(k) if v.contains(&k) => return,
        Some(k) if l.slot < v.len() => v[l.slot] = k,
        Some(k) => v.push(k),
        None => drop(v.remove(l.slot)),
    }
    cx.ed.edit(&format!("Keys of {}", a.name), |p| set(p, &a.name, l.device.name(), json!(v)));
}
fn list(ui: &mut Ui, cx: &mut Cx, a: &Actions) {
    let find = cx.ed.player.find.clone();
    ScrollArea::vertical().auto_shrink(false).id_salt("actions").show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for g in &a.groups {
            let hit = |x: &&Action| {
                x.group == g.name
                    && !x.fixed
                    && fuzzy::score(&find, &format!("{} {}", x.name, x.label.get("en"))).is_some()
            };
            let own: Vec<_> = a.list.iter().filter(hit).collect();
            if own.is_empty() || !widgets::section(ui, &word(&g.label, &g.name), "", true, |_| {}) {
                continue;
            }
            own.iter().for_each(|x| one(ui, cx, a, x));
            ui.add_space(4.0);
        }
    });
}
fn one(ui: &mut Ui, cx: &mut Cx, all: &Actions, a: &Action) {
    let (r, back) = ui.allocate_exact_size(vec2(ui.available_width(), ROW + 4.0), Sense::click());
    back.named(egui::Role::Row, &word(&a.label, &a.name)).on(cx.ed.player.pick == a.name);
    if cx.ed.player.pick == a.name {
        ui.painter().rect_filled(r, 0.0, theme::SELECT);
        if std::mem::take(&mut cx.ed.player.reveal) {
            ui.scroll_to_rect(r, Some(egui::Align::Center));
        }
    } else if back.hovered() {
        ui.painter().rect_filled(r, 0.0, theme::HOVER);
    }
    let own = entry(&cx.ed.docs.p, &a.name);
    let name = (r.width() * 0.3).clamp(110.0, 230.0);
    let ink = if own.is_some() { theme::BRIGHT } else { theme::TEXT };
    let t = widgets::cut(ui, &word(&a.label, &a.name), 12.5, ink, name - 16.0);
    ui.painter().galley(r.left_center() + vec2(12.0, -t.size().y / 2.0), t, ink);
    let place = r.with_min_x(r.left() + name).shrink2(vec2(0.0, 2.0));
    ui.scope_builder(UiBuilder::new().max_rect(place), |ui| {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let half = ui.max_rect().left() + place.width() * 0.5;
            for d in Device::ALL {
                if d == Device::Pad {
                    ui.add_space((half - ui.cursor().left()).max(8.0));
                    ui.label(RichText::new(icons::GAME_CONTROLLER).size(13.0).color(theme::FAINT));
                }
                for (slot, k) in a.on(d).iter().enumerate() {
                    cap(ui, cx, all, a, Listen { action: a.name.clone(), device: d, slot }, Some(k));
                }
                let slot = a.on(d).len();
                cap(ui, cx, all, a, Listen { action: a.name.clone(), device: d, slot }, None);
            }
        });
    });
    if back.clicked() {
        cx.ed.player.pick = if cx.ed.player.pick == a.name { String::new() } else { a.name.clone() };
    }
}
/// Eine Taste. Ein Klick wartet auf die neue und zeigt die Liste aller
fn cap(ui: &mut Ui, cx: &mut Cx, all: &Actions, a: &Action, l: Listen, key: Option<&String>) {
    let waits = cx.ed.player.listen.as_ref() == Some(&l);
    let text = match key {
        _ if waits => "Press a key …".into(),
        Some(k) => button::label(l.device, k, false, "en").unwrap_or(k.clone()),
        None => icons::PLUS.into(),
    };
    let plain = text.chars().any(char::is_alphanumeric);
    // Teilen sich zwei eine Taste, und das Spiel hat das selbst so gewollt oder übersehen?
    let same: Vec<_> = key.map_or(vec![], |k| {
        let others = all.list.iter().filter(|x| x.name != a.name && !x.fixed && x.on(l.device).contains(k));
        others.map(|x| word(&x.label, &x.name)).collect()
    });
    let mine = |n: &str| entry(&cx.ed.docs.p, n).is_some_and(|i| cx.ed.docs.p.get(i, l.device.name()).is_some());
    let odd = !same.is_empty() && mine(&a.name);
    let ink = if waits {
        theme::ACCENT
    } else if odd {
        theme::BAD
    } else {
        theme::BRIGHT
    };
    let b = Button::new(RichText::new(text).size(11.5).color(if key.is_none() && !waits { theme::FAINT } else { ink }));
    let mut b = ui.add(b.min_size(vec2(22.0, ROW - 2.0)));
    match key {
        _ if waits => {}
        Some(k) if !plain => {
            b.named(egui::Role::Button, k);
        }
        Some(_) => {}
        None => {
            b.named(egui::Role::Button, &format!("One more for {}", word(&a.label, &a.name)));
        }
    }
    if !same.is_empty() {
        b = b.on_hover_text(format!("Also: {}", same.join(", ")));
    }
    let popup = Popup::menu(&b).width(230.0).close_behavior(PopupCloseBehavior::CloseOnClickOutside);
    let mut out = None;
    let shown = popup.show(|ui| out = choice(ui, &l, key.is_some()));
    if b.clicked() && l.device == Device::Keys {
        cx.ed.player.listen = Some(l.clone());
    } else if shown.is_none() && waits && !b.clicked() {
        cx.ed.player.listen = None;
    }
    if let Some(k) = out {
        cx.ed.player.listen = None;
        put(cx, a, &l, k);
        Popup::close_all(ui.ctx());
    }
}
/// `Some(None)`: weg damit
fn choice(ui: &mut Ui, l: &Listen, have: bool) -> Option<Option<String>> {
    let mut out = None;
    let t = if l.device == Device::Keys { "Press the key, or choose it here" } else { "Choose a button" };
    ui.label(RichText::new(t).size(11.5).color(theme::WEAK));
    if have && ui.button(format!("{}  Remove", icons::TRASH)).clicked() {
        out = Some(None);
    }
    ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
        for k in all(l.device) {
            let name = button::label(l.device, &k, false, "en").unwrap_or_default();
            let ps = button::label(l.device, &k, true, "en").filter(|p| *p != name);
            let t = ps.map_or(name.clone(), |p| format!("{name}  ·  {p}"));
            if ui.selectable_label(false, t).on_hover_text(&k).clicked() {
                out = Some(Some(k));
            }
        }
    });
    out
}
fn details(ui: &mut Ui, cx: &mut Cx, a: &Action) {
    let builtin = Actions::builtin().get(&a.name).is_some();
    let own = entry(&cx.ed.docs.p, &a.name);
    ui.horizontal(|ui| {
        ui.label(theme::strong(word(&a.label, &a.name)));
        if let Some(i) = own {
            let tip = if builtin { "Back to the built-in action" } else { "Delete this action" };
            if widgets::mini(ui, if builtin { icons::ARROW_U_UP_LEFT } else { icons::TRASH }, tip).clicked() {
                cx.ed.edit(&format!("Reset {}", a.name), |p| p.delete(&[i.into()]));
            }
        }
    });
    ui.label(RichText::new(format!("input:pressed(\"{}\")", a.name)).size(11.5).color(theme::CODE).monospace());
    ui.add_space(4.0);
    let Some(i) = own else {
        let t = "This action is part of every game. Change a key, or take it over to change its name and its kind";
        ui.label(RichText::new(t).size(11.5).color(theme::WEAK));
        if ui.button("Change it for this game").clicked() {
            cx.ed.edit(&format!("Change {}", a.name), |p| set(p, &a.name, "group", json!(a.group)));
        }
        return;
    };
    let many = cx.ed.docs.p.get(i, "label").is_some_and(|l| l.is_object());
    let mut v = vec![];
    if many {
        v.push(("label.en", "Label, English", "", Hint::Auto, json!(""), ""));
        v.push(("label.de", "Label, German", "", Hint::Auto, json!(""), ""));
    } else {
        v.push(("label", "Label", "", Hint::Auto, json!(a.label.get("en")), "Name in the menu"));
    }
    v.push((
        "group",
        "Heading in the menu",
        "",
        Hint::Auto,
        json!(a.group),
        "move, combat, world, scene, or an own [[group]]",
    ));
    v.push((
        "hold",
        "Is held",
        "",
        Hint::Auto,
        json!(a.hold),
        "The player may choose a toggle instead, the script notices nothing of it",
    ));
    v.push((
        "analog",
        "Has a strength",
        "",
        Hint::Auto,
        json!(a.analog),
        "input:value(name) is 0 to 1. For throttle and brake",
    ));
    v.into_iter().map(|r| row("", r)).for_each(|f| form::row(ui, cx, &[i.into()], &f));
}
