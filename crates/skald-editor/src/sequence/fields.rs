//! Felder für Einstellungen, Schlüssel und Spuren.
use super::{
    add,
    cut::{Cut, LISTS, Pick, Shot, text},
    eval::names,
};
use crate::{
    asset::AssetKind,
    inspector::{hints::Hint, schema::Field},
};
use skald_edit::{Value, json};

/// Schlüssel, Name, Abschnitt, Aussehen, was ohne Angabe gilt, Erklärung
type Row = (&'static str, &'static str, &'static str, Hint, Value, &'static str);
fn field(at: &str, r: Row) -> Field {
    let path = if at.is_empty() { r.0.to_string() } else { format!("{at}.{}", r.0) };
    let (title, section, hint, shown, help) = (r.1.to_string(), r.2, r.3, r.4, r.5);
    Field { path, title, section, part: None, default: Value::Null, shown, help, hint }
}
fn all(at: &str, rows: Vec<Row>) -> Vec<Field> {
    rows.into_iter().map(|r| field(at, r)).collect()
}
use Hint::*;

pub fn of(c: &Cut, p: Pick) -> (String, Vec<Field>) {
    let at = format!("{}.{}", p.list, p.nr);
    if let Some(i) = c.shots.iter().position(|s| s.id == p.thing) {
        let s = &c.shots[i];
        if p.list.is_empty() {
            let name = if s.name.is_empty() { String::new() } else { format!(" · {}", s.name) };
            return (format!("Shot {}{name}", i + 1), all("", shot(s)));
        }
        if s.list(p.list).get(p.nr).is_none() {
            return Default::default();
        }
        if p.list == "key" {
            return (format!("Camera key {} of shot {}", p.nr + 1, i + 1), all(&at, camera_key()));
        }
        let t = LISTS.iter().find(|l| l.0 == p.list).map_or("Entry", |l| l.1);
        return (format!("{t} {} of shot {}", p.nr + 1, i + 1), all(&at, entry(p.list)));
    }
    let Some(k) = c.track(p.thing) else { return Default::default() };
    let title = add::track(&k.kind).0;
    if p.list.is_empty() {
        let mut v =
            all("", vec![("shot", "Starts with shot", "Track", Auto, json!(""), "Name of a shot. Empty: the start")]);
        if ["actor", "light"].contains(&k.kind.as_str()) {
            v.insert(0, field("", ("who", "Who", "Track", Thing, json!(""), "Name of a thing in the scene")));
        }
        return (title.into(), v);
    }
    let Some(key) = k.keys.get(p.nr) else { return Default::default() };
    (format!("{title}, key {}", p.nr + 1), all(&at, track_key(&k.kind, key)))
}
fn shot(s: &Shot) -> Vec<Row> {
    let mut v: Vec<Row> =
        vec![("name", "Name", "Shot", Auto, json!(""), "Tracks can start with it, and other shots can jump to it")];
    let here = "[x, y, z], or the name of a thing, or name:bone";
    if s.values.get("rig").is_some() {
        let kinds: &[&str] = &["dolly", "crane", "orbit", "follow", "vertigo", "rail"];
        let two = "One number, or the start and the end";
        v.extend::<Vec<Row>>(vec![
            ("time", "Length", "Shot", Range(0.1, 20.0, " s"), json!(3), ""),
            ("rig.kind", "Movement", "Rig", Choice(kinds), json!("dolly"), "How the camera moves around its target"),
            ("rig.at", "Around", "Rig", Point, json!([0, 0, 0]), here),
            ("rig.off", "Offset of the target", "Rig", Step(0.01, " m"), json!([0, 0, 0]), ""),
            ("rig.dist", "Distance", "Rig", Step(0.02, " m"), json!([4, 4]), two),
            ("rig.height", "Height", "Rig", Step(0.02, " m"), json!([0, 0]), two),
            ("rig.yaw", "Compass", "Rig", Step(0.5, "°"), json!([0, 0]), two),
        ]);
        if text(&s.values["rig"], "kind") == "follow" {
            v.push(("rig.offset", "Right, up, behind", "Rig", Step(0.01, " m"), json!([1.2, 0.3, 2.2]), ""));
        }
        if text(&s.values["rig"], "kind") == "rail" {
            v.push(("rig.points", "Rail", "Rig", Points(&["x", "y", "z"]), json!([]), "Points of the rail"));
        }
    } else if !s.flies() {
        v.extend::<Vec<Row>>(vec![
            ("time", "Length", "Shot", Range(0.1, 20.0, " s"), json!(3), ""),
            (
                "from",
                "Camera from",
                "Camera",
                Step(0.02, " m"),
                json!([0, 0, 0]),
                "Fly there and press K in the first half",
            ),
            ("to", "Camera to", "Camera", Step(0.02, " m"), json!([0, 0, 0]), "Without it the camera stands still"),
            ("look", "Looks at", "Camera", Point, json!([0, 0, 0]), here),
            ("look_off", "Beside it by", "Camera", Step(0.01, " m"), json!([0, 0, 0]), ""),
            ("look_to", "Looks at, end", "Camera", Point, json!([0, 0, 0]), here),
        ]);
    }
    if !s.flies() {
        v.extend::<Vec<Row>>(vec![
            ("fov", "Field of view", "Camera", Range(5.0, 110.0, "°"), json!(50), ""),
            ("fov_to", "Field of view, end", "Camera", Range(5.0, 110.0, "°"), json!(50), ""),
            ("roll", "Roll", "Camera", Range(-45.0, 45.0, "°"), json!(0), ""),
            ("aperture", "Background blur", "Camera", Range(0.0, 1.0, ""), json!(0), ""),
            ("linear", "Even pace", "Camera", Auto, json!(false), "Without it the camera starts and stops softly"),
        ]);
    }
    v.extend::<Vec<Row>>(vec![
        ("handheld", "Handheld", "Camera", Range(0.0, 2.0, ""), json!(0), "Sway of a camera on a shoulder"),
        ("cut", "Starts with a cut", "Shot", Auto, json!(true), "Off: glides from where the camera was"),
        ("fade_in", "Fade in", "Shot", Range(0.0, 5.0, " s"), json!(0), ""),
        ("fade_out", "Fade out", "Shot", Range(0.0, 5.0, " s"), json!(0), "Adds this time at the end"),
        ("mood", "Mood", "Shot", Auto, json!(""), "File in moods/"),
        ("event", "Event", "Shot", Auto, json!(""), "Scripts hear it with story.hook"),
        ("when", "Only if", "Shot", Auto, json!(""), "A condition as in dialogue"),
        ("go", "Then to", "Shot", Auto, json!(""), "Name of a shot, or end"),
    ]);
    v
}
fn camera_key() -> Vec<Row> {
    vec![
        ("t", "Time", "Key", Step(0.01, " s"), json!(0), "Seconds after the start of the shot"),
        ("pos", "Camera", "Key", Step(0.02, " m"), json!([0, 0, 0]), "Fly there and press K to set it from the view"),
        ("look", "Looks at", "Key", Step(0.02, " m"), json!([0, 0, 0]), ""),
        ("fov", "Field of view", "Key", Range(5.0, 110.0, "°"), json!(50), ""),
        ("roll", "Roll", "Key", Range(-45.0, 45.0, "°"), json!(0), ""),
        ("aperture", "Background blur", "Key", Range(0.0, 1.0, ""), json!(0), ""),
        ("focus", "Sharp at", "Key", Range(0.0, 50.0, " m"), json!(0), "Without it: where the camera looks"),
        ("mood", "Mood", "Key", Auto, json!(""), "File in moods/"),
        ("event", "Event", "Key", Auto, json!(""), "Scripts hear it with on()"),
    ]
}
fn entry(list: &str) -> Vec<Row> {
    let mut v: Vec<Row> = vec![("t", "Time", "Key", Step(0.01, " s"), json!(0), "Seconds after the start of the shot")];
    v.extend::<Vec<Row>>(match list {
        "line" => line(),
        "sound" => sound(),
        "face" => vec![
            ("who", "Who", "Key", Thing, json!(""), ""),
            ("express", "Expression", "Key", Auto, json!(""), "Empty: back to calm"),
            ("strength", "Strength", "Key", Range(0.0, 1.5, ""), json!(1), ""),
            ("fade", "Fade", "Key", Range(0.0, 3.0, " s"), json!(0.4), ""),
            ("say", "Says", "Key", Auto, json!(""), "Recording in speech/"),
        ],
        _ => vec![
            ("at", "Sharp on", "Key", Point, json!(""), "Name of a thing, name:bone or a place"),
            ("time", "Turns within", "Key", Range(0.0, 3.0, " s"), json!(0.8), ""),
        ],
    });
    v
}
fn line() -> Vec<Row> {
    vec![
        ("who", "Who", "Key", Auto, json!(""), "Speaker as in dialogue"),
        ("text", "Text", "Key", Auto, json!(""), ""),
        ("secs", "Stays for", "Key", Range(0.0, 12.0, " s"), json!(0), "Without it: by the length of the text"),
        ("voice", "Recording", "Key", Asset(AssetKind::Sound), json!(""), ""),
    ]
}
fn sound() -> Vec<Row> {
    vec![
        ("name", "Sound", "Key", Asset(AssetKind::Sound), json!(""), ""),
        ("vol", "Volume", "Key", Range(0.0, 2.0, "×"), json!(1), ""),
        ("pitch", "Pitch", "Key", Range(0.25, 4.0, "×"), json!(1), ""),
    ]
}
fn track_key(kind: &str, key: &Value) -> Vec<Row> {
    let mut v: Vec<Row> =
        vec![("t", "Time", "Key", Step(0.01, " s"), json!(0), "Seconds after the start of the track")];
    let ease: Row = ("ease", "Pace", "Key", Choice(&["smooth", "linear"]), json!("smooth"), "On the way to this key");
    v.extend::<Vec<Row>>(match kind {
        "actor" => vec![
            ("clip", "Plays", "Key", Auto, json!(""), "A clip of the character"),
            ("base", "Stands or walks with", "Key", Auto, json!(""), "Clip that stays underneath"),
            ("hold", "Stay in the last pose", "Key", Auto, json!(false), ""),
            ("speed", "Speed", "Key", Range(0.0, 3.0, "×"), json!(1), ""),
            ("fade", "Fade", "Key", Range(0.0, 2.0, " s"), json!(0.3), ""),
            ("pos", "Goes to", "Key", Step(0.02, " m"), json!([0, 0, 0]), "Characters walk, things glide"),
            ("yaw", "Faces", "Key", Range(0.0, 360.0, "°"), json!(0), ""),
            ("look", "Looks at", "Key", Thing, json!(""), ""),
            ("mood", "Expression", "Key", Auto, json!(""), ""),
            ("visible", "Visible", "Key", Auto, json!(true), ""),
        ],
        "light" => vec![
            ("power", "Power", "Key", Log(0.0, 1000.0, ""), json!(10), ""),
            ("glow", "Glow", "Key", Range(0.0, 20.0, "×"), json!(1), ""),
            ease,
        ],
        "time" => vec![("scale", "Speed of time", "Key", Range(0.02, 2.0, "×"), json!(1), ""), ease],
        "fade" => vec![("value", "Brightness", "Key", Range(0.0, 1.0, ""), json!(1), "0 = black"), ease],
        "sound" => {
            let mut s = sound();
            s.push(("at", "Heard from", "Key", Thing, json!(""), "Empty: everywhere"));
            s
        }
        "music" => vec![
            ("name", "Music", "Key", Asset(AssetKind::Sound), json!(""), "Empty: stops"),
            ("vol", "Volume", "Key", Range(0.0, 2.0, "×"), json!(1), ""),
            ("fade", "Fade", "Key", Range(0.0, 10.0, " s"), json!(2), ""),
        ],
        "fx" => vec![
            ("name", "Kind", "Key", Auto, json!(""), "staub, glut, brocken, funke …"),
            ("at", "On", "Key", Thing, json!(""), ""),
            ("pos", "Place", "Key", Step(0.02, " m"), json!([0, 0, 0]), "Used without a thing"),
            ("offset", "Offset", "Key", Step(0.01, " m"), json!([0, 0, 0]), ""),
            ("count", "Count", "Key", Step(1.0, ""), json!(20), ""),
            ("up", "Upwards", "Key", Range(0.0, 10.0, " m/s"), json!(1), ""),
            ("spread", "Spread", "Key", Range(0.0, 10.0, " m/s"), json!(1), ""),
            ("size", "Size", "Key", Range(0.0, 1.0, " m"), json!(0.05), ""),
        ],
        "line" => line(),
        "event" => vec![("name", "Name", "Key", Auto, json!(""), "Scripts hear it with on()")],
        _ => vec![ease],
    });
    if kind == "env" {
        // Dieselben Regler wie im Bereich für die Umgebung
        let env = crate::inspector::schema::fields(skald_edit::Kind::Table, "env");
        for n in names(std::slice::from_ref(key)) {
            if let Some(f) = env.iter().find(|f| f.path == n) {
                v.push((&f.path, &f.title, "Key", f.hint, f.shown.clone(), f.help));
            }
        }
    }
    v
}
