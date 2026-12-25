//! Was in dieser Szene zu hören ist: Quellen, Grundgeräusche und Türen, `[sound]` in der Szene.
use super::{list, within};
use crate::named::Named;
use crate::{
    editor::Cx,
    theme::{self, ROW, icons, widgets},
};
use egui::{Align2, FontId, ScrollArea, Sense, Ui, vec2};
use serde_json::{Value, json};
use skald_edit::{Project, ThingId};

mod one;

/// Liste, Name, Symbol, was dort steht
const LISTS: &[(&str, &str, &str, &str)] = &[
    ("emitter", "Things that sound", icons::SPEAKER_HIGH, "A source: a point, a river, a waterfall"),
    ("ambience", "What the place sounds like", icons::WIND, "A loop around the listener"),
    ("portal", "Doors and windows", icons::DOOR_OPEN, "An opening that a script shuts and opens"),
];

fn file(cx: &Cx) -> String {
    format!("scenes/{}.toml", cx.ed.docs.scene)
}
fn things(p: &Project, file: &str) -> Vec<ThingId> {
    p.list(file).into_iter().filter(|i| i.key == "sound").map(|i| i.id).collect()
}
/// Das Stück Text, in dem diese Liste steht, sonst irgendeines von `[sound]`
fn holder(p: &Project, file: &str, l: &str) -> Option<ThingId> {
    let all = things(p, file);
    all.iter().copied().find(|i| p.get(*i, l).is_some()).or(all.first().copied())
}
fn entries(p: &Project, file: &str, l: &str) -> Vec<Value> {
    let v = holder(p, file, l).and_then(|i| p.get(i, l));
    v.and_then(|v| v.as_array().cloned()).unwrap_or_default()
}
/// Wohin die Kamera schaut, auf Zentimeter
fn looked_at(cx: &Cx) -> Value {
    let c = cx.ed.look.cam.pivot();
    let v = [c.x, c.y, c.z].map(|x| crate::inspector::value::tidy((x as f64 * 100.0).round() / 100.0));
    json!(v)
}
pub fn bar(ui: &mut Ui, cx: &mut Cx) {
    for (l, name, icon, tip) in LISTS {
        if !widgets::mini(ui, icon, &format!("Add: {name}. {tip}")).clicked() {
            continue;
        }
        let new = match *l {
            "emitter" => json!({ "sound": "synth:brook", "pos": looked_at(cx) }),
            "ambience" => json!({ "sound": "synth:wind", "outside": true }),
            _ => json!({ "name": "door", "pos": looked_at(cx) }),
        };
        let file = file(cx);
        let k = entries(&cx.ed.docs.p, &file, l).len();
        let done = cx.ed.edit("Add a sound to the scene", |p| match holder(p, &file, l) {
            Some(i) => p.insert_table(i, l, k, new),
            None => {
                let i = p.add_table(&file, "sound", false, json!({ "space": true }))?;
                p.insert_table(i, l, 0, new)
            }
        });
        if done.is_some() {
            cx.ed.sound.at = Some((l, k));
        }
    }
}
pub fn ui(ui: &mut Ui, cx: &mut Cx) {
    let file = file(cx);
    let (left, right) = list(ui, 0.45);
    within(ui, left, |ui| {
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut none = true;
            for (l, name, icon, _) in LISTS {
                let all = entries(&cx.ed.docs.p, &file, l);
                none &= all.is_empty();
                if !all.is_empty() && widgets::section(ui, name, icon, true, |_| {}) {
                    all.iter().enumerate().for_each(|(k, v)| row(ui, cx, l, k, v));
                }
            }
            if none {
                let t = "Add one with the buttons above. It starts where the camera looks";
                widgets::empty(ui, icons::SPEAKER_SLASH, "Nothing sounds in this scene by itself", t);
            }
        });
    });
    within(ui, right, |ui| {
        ScrollArea::vertical().auto_shrink(false).id_salt("one").show(ui, |ui| match cx.ed.sound.at {
            Some((l, k)) if k < entries(&cx.ed.docs.p, &file, l).len() => one::ui(ui, cx, &file, l, k),
            _ => one::room(ui, cx, &file),
        });
    });
}
fn row(ui: &mut Ui, cx: &mut Cx, l: &'static str, k: usize, v: &Value) {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW + 1.0), Sense::click());
    let on = cx.ed.sound.at == Some((l, k));
    if on || resp.hovered() {
        ui.painter().rect_filled(r, 0.0, if on { theme::SELECT } else { theme::HOVER });
    }
    let t = |k: &str| v[k].as_str().filter(|t| !t.is_empty());
    let name = t("name").or(t("sound")).unwrap_or("?");
    resp.named(egui::Role::Row, name).on(on);
    let more = match (t("on"), &v["path"], t("name")) {
        (Some(on), ..) => format!("at every {on}"),
        (_, Value::Array(p), _) if !p.is_empty() => format!("along {} points", p.len()),
        (.., Some(_)) => t("sound").unwrap_or_default().into(),
        _ => String::new(),
    };
    let (g, left) = (ui.painter(), Align2::LEFT_CENTER);
    let end = g.text(r.left_center() + vec2(26.0, 0.0), left, name, FontId::proportional(12.5), theme::TEXT);
    g.text(end.right_center() + vec2(8.0, 0.0), left, more, FontId::proportional(11.5), theme::FAINT);
    if resp.clicked() {
        cx.ed.sound.at = if on { None } else { Some((l, k)) };
    }
    // Ein Doppelklick bringt die Kamera hin
    if resp.double_clicked()
        && let Some(p) = v["pos"].as_array()
    {
        let n = |i: usize| p.get(i).and_then(|x| x.as_f64()).unwrap_or(0.0) as f32;
        cx.ed.look.goal = Some(cx.ed.look.cam.focus(glam::Vec3::new(n(0), n(1), n(2)), 2.0));
        cx.ed.sound.at = Some((l, k));
    }
}
