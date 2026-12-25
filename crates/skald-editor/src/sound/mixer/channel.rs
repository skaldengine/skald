//! Ein Kanal des Mischpults: wohin er läuft, Filter, Kompressor und für wen er leiser wird.
use super::{BUILT_IN, find, quoted, set};
use crate::{
    editor::Cx,
    inspector::{form, hints::Hint, schema::rows},
    theme::{self, icons, widgets},
};
use egui::{ComboBox, RichText, Ui};
use serde_json::{Value, json};
use skald_edit::ThingId;

/// Was alle Teile brauchen
struct Channel<'a> {
    files: &'a [String],
    name: &'a str,
    all: &'a [String],
    own: Option<ThingId>,
    /// Name, wie er in einem Weg steht
    at: String,
}
pub fn ui(ui: &mut Ui, cx: &mut Cx, files: &[String], all: &[String]) {
    let name = &cx.ed.sound.bus.clone();
    let c = Channel { files, name, all, own: find(&cx.ed.docs.p, files, "bus", name), at: quoted(name) };
    ui.horizontal(|ui| {
        ui.label(theme::strong(name));
        let Some(i) = c.own else { return };
        let builtin = BUILT_IN.contains(&&name[..]);
        let icon = if builtin { icons::ARROW_U_UP_LEFT } else { icons::TRASH };
        if widgets::mini(ui, icon, if builtin { "Back to the built-in channel" } else { "Delete" }).clicked() {
            cx.ed.edit(&format!("Remove the settings of {name}"), |p| p.unset(i, &c.at));
        }
    });
    if name != "master" {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Runs into").size(12.0).color(theme::WEAK));
            let now = c.own.and_then(|i| cx.ed.docs.p.get(i, &format!("{}.parent", c.at)));
            let now = now.and_then(|v| v.as_str().map(String::from)).unwrap_or("master".into());
            if let Some(to) = other(ui, "parent", &c, &now) {
                cx.ed.edit(&format!("Where {name} runs"), |p| set(p, files, "bus", name, "parent", json!(to)));
            }
        });
    }
    let new = json!({ "kind": "highpass", "hz": 100 });
    if let Some((i, n)) = part(ui, cx, &c, "eq", "Filters", new) {
        (0..n).for_each(|k| filter(ui, cx, &c, i, k));
    }
    let new = json!({ "by": "voice", "amount": -8 });
    if let Some((i, n)) = part(ui, cx, &c, "duck", "Quieter while others play", new) {
        (0..n).for_each(|k| duck(ui, cx, &c, i, k));
    }
    compress(ui, cx, &c);
}
fn filter(ui: &mut Ui, cx: &mut Cx, c: &Channel, i: ThingId, k: usize) {
    const KINDS: &[&str] = &["lowpass", "highpass", "bandpass", "low", "high", "peak"];
    let shelves = "low and high are shelves: they raise or lower everything beyond the frequency";
    let v = vec![
        ("kind", "Kind", "", Hint::Choice(KINDS), json!("lowpass"), shelves),
        ("hz", "Frequency", "", Hint::Log(20.0, 20000.0, " Hz"), json!(1000), ""),
        ("db", "Raise or lower", "", Hint::Range(-24.0, 24.0, " dB"), json!(0), "For shelves and peak"),
        ("q", "Sharpness", "", Hint::Range(0.1, 10.0, ""), json!(0.7), ""),
    ];
    let path = format!("{}.eq.{k}", c.at);
    rows(&path, v).iter().for_each(|f| form::row(ui, cx, &[i.into()], f));
    remove(ui, cx, i, &path);
}
fn duck(ui: &mut Ui, cx: &mut Cx, c: &Channel, i: ThingId, k: usize) {
    let path = format!("{}.duck.{k}", c.at);
    ui.horizontal(|ui| {
        ui.label(RichText::new("  While this plays").size(12.0).color(theme::WEAK));
        let now = cx.ed.docs.p.get(i, &format!("{path}.by")).and_then(|v| v.as_str().map(String::from));
        if let Some(to) = other(ui, &path, c, &now.unwrap_or_default()) {
            cx.ed.edit("Which channel comes first", |p| p.set(i, &format!("{path}.by"), json!(to)));
        }
    });
    let v = vec![
        ("amount", "Quieter by", "", Hint::Range(-30.0, 0.0, " dB"), json!(-8), ""),
        ("over", "From a level of", "", Hint::Range(-60.0, 0.0, " dB"), json!(-45), ""),
        ("attack", "Goes down in", "", Hint::Step(0.01, " s"), json!(0.12), ""),
        ("release", "Comes back in", "", Hint::Step(0.01, " s"), json!(0.7), ""),
    ];
    rows(&path, v).iter().for_each(|f| form::row(ui, cx, &[i.into()], f));
    remove(ui, cx, i, &path);
}
fn remove(ui: &mut Ui, cx: &mut Cx, i: ThingId, path: &str) {
    if ui.small_button(RichText::new(format!("{}  Remove", icons::TRASH)).size(11.0)).clicked() {
        cx.ed.edit("Remove from a mixer channel", |p| p.unset(i, path));
    }
    ui.add_space(5.0);
}
fn compress(ui: &mut Ui, cx: &mut Cx, c: &Channel) {
    let path = format!("{}.compress", c.at);
    let have = c.own.filter(|i| cx.ed.docs.p.get(*i, &path).is_some());
    let mut act = false;
    let open = widgets::section(ui, "Compressor", icons::ARROWS_IN_LINE_VERTICAL, have.is_some(), |ui| {
        let icon = if have.is_some() { icons::TRASH } else { icons::PLUS };
        act = widgets::mini(ui, icon, "Loud parts get quieter").clicked();
    });
    if act {
        cx.ed.edit(&format!("Compressor of {}", c.name), |p| match have {
            Some(i) => p.unset(i, &path),
            None => set(p, c.files, "bus", c.name, "compress", json!({ "over": -18, "ratio": 3 })),
        });
        return widgets::open_section(ui, "Compressor", have.is_none());
    }
    let Some(i) = have.filter(|_| open) else { return };
    let v = vec![
        ("over", "From a level of", "", Hint::Range(-60.0, 0.0, " dB"), json!(-18), ""),
        ("ratio", "Ratio", "", Hint::Range(1.0, 20.0, " : 1"), json!(3), ""),
        ("knee", "Soft over", "", Hint::Range(0.0, 24.0, " dB"), json!(6), ""),
        ("attack", "Takes hold in", "", Hint::Step(0.001, " s"), json!(0.008), ""),
        ("release", "Lets go in", "", Hint::Step(0.01, " s"), json!(0.18), ""),
        ("makeup", "Louder afterwards", "", Hint::Range(0.0, 24.0, " dB"), json!(0), ""),
    ];
    rows(&path, v).iter().for_each(|f| form::row(ui, cx, &[i.into()], f));
}
/// Überschrift einer Liste mit Plus. Rückgabe, wenn sie offen ist: wo sie steht und wie viele es sind
fn part(ui: &mut Ui, cx: &mut Cx, c: &Channel, key: &str, title: &str, new: Value) -> Option<(ThingId, usize)> {
    let path = format!("{}.{key}", c.at);
    let list = c.own.and_then(|i| cx.ed.docs.p.get(i, &path));
    let len = list.and_then(|v| v.as_array().map(Vec::len)).unwrap_or(0);
    let mut add = false;
    let open = widgets::section(ui, title, icons::SLIDERS_HORIZONTAL, len > 0, |ui| {
        add = widgets::mini(ui, icons::PLUS, "Add one").clicked();
    });
    if add {
        cx.ed.edit(&format!("Add to {title}"), |p| match c.own.filter(|_| len > 0) {
            Some(i) => p.insert_item(i, &path, len, new),
            None => set(p, c.files, "bus", c.name, key, json!([new])),
        });
        widgets::open_section(ui, title, true);
        return None;
    }
    c.own.filter(|_| open).map(|i| (i, len))
}
/// Einen anderen Kanal wählen
fn other(ui: &mut Ui, salt: &str, c: &Channel, now: &str) -> Option<String> {
    let mut out = None;
    let list = ComboBox::from_id_salt(salt).width(130.0).selected_text(now).icon(widgets::caret).show_ui(ui, |ui| {
        for b in c.all.iter().filter(|b| *b != c.name) {
            if ui.selectable_label(b == now, b).clicked() {
                out = Some(b.clone());
            }
        }
    });
    crate::named::Named::named(&list.response, egui::Role::ComboBox, "Another channel");
    out
}
