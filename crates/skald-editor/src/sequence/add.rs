//! Neues in einer Zwischenszene: Einstellungen, Spuren, Einträge.
use super::{
    cut::{Cut, Pick, Shot},
    edit::secs,
};
use crate::{
    editor::{Cx, Editor},
    pose,
    theme::icons,
};
use egui::{RichText, Ui};
use skald_edit::{ThingId, Value, json};

/// Art, Name, Zeichen, Werte eines neuen Schlüssels
pub const TRACKS: &[(&str, &str, &str, &str)] = &[
    ("actor", "Character or thing", icons::PERSON_SIMPLE_RUN, r#"{"clip": ""}"#),
    ("light", "Light or glow", icons::LIGHTBULB, r#"{"power": 10}"#),
    ("env", "Light and weather", icons::SUN_HORIZON, r#"{"fog": 0.01}"#),
    ("fade", "Fade to black", icons::CIRCLE_HALF, r#"{"value": 1}"#),
    ("time", "Slow motion", icons::TIMER, r#"{"scale": 0.4}"#),
    ("sound", "Sound", icons::SPEAKER_HIGH, r#"{"name": ""}"#),
    ("music", "Music", icons::MUSIC_NOTES, r#"{"name": ""}"#),
    ("fx", "Particles", icons::SPARKLE, r#"{"name": "funke", "pos": [0, 1, 0]}"#),
    ("line", "Spoken line", icons::CHAT_TEXT, r#"{"text": "…"}"#),
    ("event", "Event for scripts", icons::LIGHTNING, r#"{"name": "event"}"#),
];
pub fn track(kind: &str) -> (&'static str, &'static str) {
    TRACKS.iter().find(|t| t.0 == kind).map_or(("Track", icons::QUESTION), |t| (t.1, t.2))
}

pub fn create(cx: &mut Cx, name: &str) {
    let name = name.trim().to_lowercase().replace([' ', '/', '\\', '.'], "_");
    if name.is_empty() {
        return;
    }
    let file = format!("cutscenes/{name}.toml");
    let first = still(cx.ed);
    let done = cx.ed.edit("New cutscene", |p| {
        p.create(&file)?;
        p.add_table(&file, "shot", true, first)
    });
    if done.is_some() {
        cx.ed.open_cut(&file);
    }
}
/// Eine stehende Einstellung mit dem Blick des Editors
fn still(ed: &Editor) -> Value {
    let c = ed.look.view();
    let fov = (c.fov * 10.0).round() / 10.0;
    json!({ "time": 3, "from": pose::round(c.pos, 100.0), "look": pose::round(c.pivot(), 100.0), "fov": fov })
}
fn flight(ed: &Editor) -> Value {
    let c = ed.look.view();
    let to = c.pos + c.forward() * c.dist.min(4.0) * 0.4;
    let key = |t: f32, p| json!({ "t": secs(t), "pos": pose::round(p, 100.0), "look": pose::round(c.pivot(), 100.0) });
    json!({ "key": [key(0.0, c.pos), key(4.0, to)] })
}
fn rig(ed: &Editor) -> Value {
    let named = |i: &skald_edit::Item| ed.docs.p.info(i.thing).map(|i| i.name).filter(|n| !n.is_empty());
    let c = ed.look.view();
    let at = ed.select.items().first().and_then(named).map_or(pose::round(c.pivot(), 100.0), Value::from);
    let d = (c.dist * 10.0).round() / 10.0;
    let rig =
        json!({ "kind": "dolly", "at": at, "dist": [d, d * 0.6], "height": 1, "yaw": (c.yaw + 180.0).round() % 360.0 });
    json!({ "time": 4, "rig": rig })
}
/// Hinter der Einstellung, in der die Zeit gerade steht
fn shot(ed: &mut Editor, c: &Cut, v: Value) {
    let (file, after) = (ed.sequence.file.clone(), c.at(ed.sequence.time).map(|i| c.shots[i].id));
    let new = ed.edit("Add a shot", |p| {
        let id = p.add_table(&file, "shot", true, v)?;
        if let Some(a) = after {
            p.move_to(&[id], &file, Some(a))?;
        }
        Ok(id)
    });
    if let Some(id) = new {
        ed.sequence.pick = Some(Pick::whole(id));
        let c = ed.cut();
        ed.sequence.time = c.shot(id).map_or(0.0, |s| s.start);
    }
}
fn fresh(values: &str, t: f32) -> Value {
    let mut v: Value = serde_json::from_str(values).unwrap_or(json!({}));
    v["t"] = secs(t.max(0.0));
    v
}
fn new_track(ed: &mut Editor, kind: &str, values: &str) {
    let (file, t) = (ed.sequence.file.clone(), ed.sequence.time);
    let named = |i: skald_edit::Item| ed.docs.p.info(i.thing).map(|i| i.name).filter(|n| !n.is_empty());
    let who = ed.select.primary().and_then(named).unwrap_or_default();
    let mut v = json!({ "kind": kind, "key": [fresh(values, t)] });
    if ["actor", "light"].contains(&kind) {
        v["who"] = who.into();
    }
    if let Some(id) = ed.edit("Add a track", |p| p.add_table(&file, "track", true, v)) {
        ed.sequence.pick = Some(Pick::whole(id));
    }
}
/// Neuer Schlüssel einer Spur oder Eintrag einer Einstellung. `at`: Sekunde auf der ganzen Achse
pub fn key(ed: &mut Editor, c: &Cut, thing: ThingId, list: &'static str, at: f32) {
    let (start, times) = c.times(thing, list);
    let t = (at - start).max(0.0);
    let nr = times.iter().take_while(|x| **x <= t).count();
    let v = match c.track(thing) {
        // Was der Schlüssel davor sagt, gilt auch hier, bis man es ändert
        Some(k) => match k.keys.get(nr.saturating_sub(1)) {
            Some(old) => {
                let mut v = old.clone();
                v["t"] = secs(t);
                v
            }
            None => fresh(TRACKS.iter().find(|x| x.0 == k.kind).map_or("{}", |x| x.3), t),
        },
        None => fresh(
            match list {
                "line" => r#"{"text": "…"}"#,
                "face" => r#"{"who": "", "express": ""}"#,
                "focus_pull" => r#"{"at": ""}"#,
                _ => r#"{"name": ""}"#,
            },
            t,
        ),
    };
    if ed.edit("Add a key", |p| p.insert_item(thing, list, nr, v)).is_some() {
        ed.sequence.pick = Some(Pick { thing, list, nr });
    }
}
pub fn menu(ui: &mut Ui, cx: &mut Cx, c: &Cut) {
    ui.menu_button(RichText::new(format!("{}  Add", icons::PLUS)).size(12.0), |ui| {
        let line = |icon: &str, t: &str| format!("{icon}   {t}");
        for (icon, t, tip, make) in [
            (
                icons::FRAME_CORNERS,
                "Shot",
                "From this view, still or towards a second point",
                still as fn(&Editor) -> Value,
            ),
            (icons::PATH, "Camera flight", "Through any number of keys", flight),
            (icons::ARROWS_CLOCKWISE, "Camera on a rig", "Dolly, crane, orbit around the selection", rig),
        ] {
            if ui.button(line(icon, t)).on_hover_text(tip).clicked() {
                let v = make(cx.ed);
                shot(cx.ed, c, v);
                ui.close();
            }
        }
        ui.separator();
        for (kind, t, icon, values) in TRACKS {
            if ui.button(line(icon, t)).clicked() {
                new_track(cx.ed, kind, values);
                ui.close();
            }
        }
        if let Some(s) = c.at(cx.ed.sequence.time).map(|i| &c.shots[i]) {
            ui.separator();
            within(ui, cx.ed, c, s);
        }
    });
}
/// Was an einer Einstellung hängt und mit ihr wandert
fn within(ui: &mut Ui, ed: &mut Editor, c: &Cut, s: &Shot) {
    ui.menu_button(format!("{}   In this shot", icons::FILM_SLATE), |ui| {
        let what =
            [("line", "Spoken line"), ("sound", "Sound"), ("face", "Face"), ("focus_pull", "Focus on something")];
        for (list, t) in what {
            if ui.button(t).clicked() {
                key(ed, c, s.id, list, ed.sequence.time);
                ui.close();
            }
        }
    });
}
