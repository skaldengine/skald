//! Angaben zu einem Klang der Szene, oder zum Raum, wenn keiner gewählt ist.
use super::{LISTS, holder, looked_at, things};
use crate::{
    editor::Cx,
    inspector::{
        form,
        hints::Hint,
        schema::{Row, rows},
    },
    theme::{self, icons, widgets},
};
use egui::{RichText, Ui};
use serde_json::json;
use skald_edit::ThingId;

pub fn room(ui: &mut Ui, cx: &mut Cx, file: &str) {
    let Some(i) = things(&cx.ed.docs.p, file).first().copied() else { return };
    let surface = "A surface: stone, wood, grass, snow …";
    let v: Vec<Row> = vec![
        ("space", "Echo and obstacles", "", Hint::Auto, json!(false), "Computed from the colliders of the scene"),
        ("reverb", "Reverberation", "", Hint::Range(0.0, 3.0, ""), json!(1), "1 = as computed"),
        ("echo", "Single echoes", "", Hint::Range(0.0, 3.0, ""), json!(1), "1 = as computed"),
        ("ground", "Terrain sounds like", "", Hint::Auto, json!("earth"), surface),
        ("walls", "Unknown things sound like", "", Hint::Auto, json!("stone"), surface),
        ("bodies", "Loose bodies are audible", "", Hint::Auto, json!(false), "They hit, roll and slide"),
    ];
    ui.label(theme::strong("The room"));
    rows("", v).iter().for_each(|f| form::row(ui, cx, &[i.into()], f));
}
pub fn ui(ui: &mut Ui, cx: &mut Cx, file: &str, l: &'static str, k: usize) {
    let Some(i) = holder(&cx.ed.docs.p, file, l) else { return };
    let title = LISTS.iter().find(|x| x.0 == l).unwrap().1;
    let at = format!("{l}.{k}");
    ui.horizontal(|ui| {
        ui.label(theme::strong(title));
        if widgets::mini(ui, icons::TRASH, "Delete").clicked() {
            cx.ed.edit("Remove a sound from the scene", |p| p.unset(i, &at));
            cx.ed.sound.at = None;
        }
        if l != "ambience" && widgets::mini(ui, icons::CROSSHAIR, "Put it where the camera looks").clicked() {
            let v = looked_at(cx);
            cx.ed.edit("Move a sound", |p| p.set(i, &format!("{at}.pos"), v));
        }
    });
    if cx.ed.sound.at.is_none() {
        return;
    }
    form::show(ui, cx, &[i.into()], &rows(&at, fields(l)), "");
    if l == "ambience" {
        details(ui, cx, i, &at);
    }
}
fn fields(l: &str) -> Vec<Row> {
    let (m, turn) = (Hint::Step(0.02, " m"), Hint::Range(-180.0, 180.0, "°"));
    let (level, place) = ("Level", "Where");
    let vol = ("vol", "Volume", level, Hint::Range(0.0, 3.0, ""), json!(1), "1 = as recorded");
    let from = "A file in sounds/, or synth:wind, synth:brook, synth:fire …";
    let sound = ("sound", "Sound", level, Hint::Auto, json!(""), from);
    let four = "For computed sounds: power, tone, grain, own";
    let values = ("values", "Values", level, Hint::Step(0.01, ""), json!([0.5, 1, 0.5, 0.5]), four);
    let fade = |s: i32| ("fade", "Appears within", level, Hint::Step(0.05, " s"), json!(s), "");
    let zero = json!([0, 0, 0]);
    let single = "Shortest and longest: single sounds instead of a loop";
    let on = "At every thing with this name, model or tag. The place is then the offset from it";
    let near = "Up to this distance it stays equally loud";
    match l {
        "emitter" => vec![
            sound,
            vol,
            ("pitch", "Pitch", level, Hint::Range(0.25, 4.0, ""), json!(1), ""),
            values,
            ("every", "Pause between", level, Hint::Step(0.1, " s"), json!([0, 0]), single),
            fade(1),
            ("name", "Name", place, Hint::Auto, json!(""), ""),
            ("pos", "Place", place, m, zero.clone(), "Right, up, back"),
            ("on", "At every", place, Hint::Auto, json!(""), on),
            ("path", "Along a line", place, Hint::Points(&["x", "y", "z"]), json!([]), "Such as a river"),
            ("box", "Box around it", place, m, zero, "For a waterfall or the crown of a forest"),
            ("yaw", "Turn of the box", place, turn, json!(0), ""),
            ("range", "Heard up to", place, Hint::Step(0.5, " m"), json!(20), ""),
            ("size", "Size of the source", place, Hint::Step(0.05, " m"), json!(0), near),
        ],
        "ambience" => vec![
            sound,
            vol,
            values,
            ("outside", "Comes from outdoors", level, Hint::Auto, json!(false), "Indoors it comes through openings"),
            fade(2),
            ("pos", "Middle", place, m, zero.clone(), ""),
            ("size", "Edges", place, m, zero, "Everywhere, if not set"),
            ("edge", "Fades over", place, Hint::Step(0.1, " m"), json!(5), "Beyond the edge"),
        ],
        _ => vec![
            ("name", "Name", place, Hint::Auto, json!(""), "audio:portal(name, 0.5)"),
            ("open", "Open", place, Hint::Range(0.0, 1.0, ""), json!(1), "0 = shut"),
            ("pos", "Middle", place, m, zero, ""),
            ("size", "Width and height", place, m, json!([1, 2]), ""),
            ("yaw", "Turn", place, turn, json!(0), "0 = the opening faces along z"),
            ("loss", "Shut, it takes away", place, Hint::Step(0.5, " dB"), json!([-14, -24, -36]), "Low, middle, high"),
        ],
    }
}
/// Vögel, Knacken: was hin und wieder irgendwo zu hören ist
fn details(ui: &mut Ui, cx: &mut Cx, i: ThingId, at: &str) {
    let path = format!("{at}.detail");
    let n = cx.ed.docs.p.get(i, &path).and_then(|v| v.as_array().map(Vec::len)).unwrap_or(0);
    let mut add = false;
    let open = widgets::section(ui, "Now and then", icons::BIRD, n > 0, |ui| {
        add = widgets::mini(ui, icons::PLUS, "Something heard now and then around the listener").clicked();
    });
    if add {
        let new = json!({ "sound": "synth:wood", "every": [5, 15] });
        cx.ed.edit("Add something heard now and then", |p| p.insert_table(i, &path, n, new));
        return widgets::open_section(ui, "Now and then", true);
    }
    for k in (0..n).filter(|_| open) {
        let v: Vec<Row> = vec![
            ("sound", "Sound", "", Hint::Auto, json!(""), ""),
            ("every", "Pause", "", Hint::Step(0.1, " s"), json!([5, 15]), "From, to"),
            ("distance", "Distance", "", Hint::Step(0.1, " m"), json!([8, 25]), "From, to"),
            ("height", "Height", "", Hint::Step(0.1, " m"), json!([0, 5]), "Above the listener"),
            ("vol", "Volume", "", Hint::Step(0.01, ""), json!([0.6, 1]), "At random within these limits"),
        ];
        ui.push_id(k, |ui| {
            rows(&format!("{path}.{k}"), v).iter().for_each(|f| form::row(ui, cx, &[i.into()], f));
            if ui.small_button(RichText::new(format!("{}  Remove", icons::TRASH)).size(11.0)).clicked() {
                cx.ed.edit("Remove something heard now and then", |p| p.unset(i, &format!("{path}.{k}")));
            }
            ui.add_space(5.0);
        });
    }
}
