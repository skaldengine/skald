//! Bewegungen als TOML: `clips/<name>.toml` für das Bauteil `clip`, und die Zeile, mit der ein Ding es bekommt.
use super::{
    keys::Key,
    moves::Track,
    text::{digits, place},
};
use glam::{Quat, Vec3};
use std::{
    collections::{BTreeMap, HashMap},
    fmt::Write,
};

/// Alle Bewegungen einer Datei
pub fn file(tracks: &[Track]) -> String {
    let mut s = String::from(
        "# How things move, for parts.clip. A row is a time in seconds and how far the thing is from its place then:\n\
         # pos in metres along its axes, turn as a quaternion (x, y, z, w), size as a factor\n",
    );
    for t in tracks {
        let _ = write!(
            s,
            "\n[[track]]\nthing = \"{}\"\nclip = \"{}\"\nsecs = {}\nloop = {}\n",
            t.thing,
            t.clip,
            digits(t.secs, 4),
            t.round
        );
        list(&mut s, "pos", &t.keys, |k| place(k.pos).join(", "), |k| k.pos.length() < 1e-3);
        let turn = |k: &Key| k.turn.to_array().map(|x| digits(x, 5)).join(", ");
        list(&mut s, "turn", &t.keys, turn, |k| k.turn.dot(Quat::IDENTITY).abs() > 1.0 - 1e-6);
        list(&mut s, "size", &t.keys, |k| digits(k.size, 4), |k| (k.size - 1.0).abs() < 1e-3);
    }
    s
}
/// Eine Größe über die Zeit. Sie fehlt, wenn sie immer die vom Platz in der Szene ist
fn list(s: &mut String, name: &str, keys: &[Key], text: impl Fn(&Key) -> String, usual: impl Fn(&Key) -> bool) {
    if keys.iter().all(usual) {
        return;
    }
    let rows: Vec<(f32, String)> = keys.iter().map(|k| (k.t, text(k))).collect();
    let _ = writeln!(s, "{name} = [");
    for (i, (t, row)) in rows.iter().enumerate() {
        // Was vorher und nachher gleich ist, muss nicht dastehen
        let same = |k: Option<usize>| k.and_then(|k| rows.get(k)).is_none_or(|r| r.1 == *row);
        if i == 0 || !(same(Some(i - 1)) && same(Some(i + 1))) {
            let _ = writeln!(s, "  {}, {row},", digits(*t, 4));
        }
    }
    *s += "]\n";
}

/// Was man aufmacht, statt dass es von selbst losgeht
fn opens(name: &str) -> bool {
    let part = |w: &str| {
        let any =
            ["open", "door", "gate", "drawer", "hatch", "shutter"].iter().any(|o| w.starts_with(o) || w.ends_with(o));
        any && !["outdoor", "indoor", "frigate"].contains(&w)
    };
    let mut words = name.split('_').map(|w| w.trim_end_matches(|c: char| c.is_ascii_digit()));
    words.any(|w| part(w) || ["lid", "chest", "flap"].contains(&w))
}
/// Je Ding die Zeile `parts.clip`. `file`: Name der Datei in `clips/`. Dazu, wie viele auf jemanden warten
pub fn parts(file: &str, tracks: &[Track]) -> (HashMap<String, String>, usize) {
    let mut by: BTreeMap<&str, Vec<&Track>> = BTreeMap::new();
    tracks.iter().for_each(|t| by.entry(&t.thing).or_default().push(t));
    let first = |all: &[&Track]| -> usize { all.iter().position(|t| t.round).unwrap_or(0) };
    // Der Name der Datei steht vor jedem Ding und sagt nichts darüber
    let all = file.rsplit('/').next().unwrap_or_default();
    let door = |t: &Track| opens(t.thing.strip_prefix(all).unwrap_or(&t.thing)) || opens(&t.clip);
    // Was zusammenhängt, geht mit einem Griff auf: Alle anderen folgen dem ersten
    let mut lead: HashMap<(usize, &str), &str> = HashMap::new();
    for t in tracks {
        let all = &by[t.thing.as_str()];
        if door(all[first(all)]) {
            lead.entry((t.top, t.clip.as_str())).or_insert(&t.thing);
        }
    }
    let mut out = HashMap::new();
    for (thing, all) in &by {
        let t = all[first(all)];
        let mut s = format!("parts.clip = {{ file = \"{file}\", track = \"{thing}\"");
        if all.len() > 1 {
            s += &format!(", clip = \"{}\"", t.clip);
        }
        s += match lead.get(&(t.top, t.clip.as_str())) {
            Some(l) if l == thing => String::from(", play = \"once\", use = \"Open\""),
            Some(l) => format!(", play = \"once\", needs = [\"{l}\"]"),
            None if t.round => String::new(),
            None => ", play = \"once\"".into(),
        }
        .as_str();
        s += " }\n";
        out.insert(thing.to_string(), s);
    }
    (out, lead.len())
}

/// Flug einer Kamera als `cutscenes/<name>.toml`. `pos`, `dir`, `up`: ihre Lage in der Szene
pub fn flight(t: &Track, pos: Vec3, dir: Vec3, up: Vec3, fov: f32) -> String {
    // Zwischen den Punkten liegt eine weiche Kurve. Gleich weit auseinander schwingt sie nicht über
    let n = ((t.secs / STEP).ceil() as usize).clamp(1, 5000);
    let mut s = String::from(
        "# The camera of the imported file, see skald docs cutscenes\nbars = false\n\n[[shot]]\nkey = [\n",
    );
    for i in 0..=n {
        let k = Key::along(&t.keys, t.secs * i as f32 / n as f32);
        let (dir, up, at) = (k.turn * dir, k.turn * up, pos + k.pos);
        let level = Vec3::Y - dir * dir.y;
        let roll = level.cross(up).dot(dir).atan2(level.dot(up)).to_degrees();
        let fov = if i == 0 { format!(", fov = {}", digits(fov, 2)) } else { String::new() };
        let roll = if level.length() > 0.05 { digits(roll, 2) } else { "0".into() };
        let _ = writeln!(
            s,
            "  {{ t = {}, pos = [{}], look = [{}], roll = {roll}{fov} }},",
            digits(t.secs * i as f32 / n as f32, 4),
            place(at).join(", "),
            place(at + dir * 5.0).join(", ")
        );
    }
    s + "]\n"
}
/// Sekunden zwischen zwei Punkten eines Flugs
const STEP: f32 = 0.2;

#[cfg(test)]
mod tests {
    use super::*;
    fn track(thing: &str, clip: &str, round: bool, top: usize) -> Track {
        let keys = vec![Key::REST, Key { t: 2.0, pos: Vec3::X, ..Key::REST }];
        Track { thing: thing.into(), clip: clip.into(), secs: 2.0, round, top, keys }
    }
    #[test]
    fn doors_wait_and_wheels_turn() {
        let all = [
            track("gate_door", "swing", false, 1),
            track("gate_handle", "swing", false, 1),
            track("gate_mill", "spin", true, 2),
            track("gate_cart", "drive", false, 3),
            track("gate_cart", "wobble", true, 3),
        ];
        let (p, doors) = parts("clips/gate", &all);
        let of = |n: &str| p[n].as_str();
        assert_eq!(doors, 1);
        assert!(of("gate_door").contains("use = \"Open\"") && of("gate_handle").contains("needs = [\"gate_door\"]"));
        assert_eq!(of("gate_mill"), "parts.clip = { file = \"clips/gate\", track = \"gate_mill\" }\n");
        assert!(of("gate_cart").contains("clip = \"wobble\"") && !of("gate_cart").contains("play"));
        assert!(p.values().all(|s| s.parse::<toml::Table>().is_ok()));
    }
    #[test]
    fn a_door_is_known_by_its_name() {
        assert!(["frontdoor2", "door_l", "old_gate", "gates", "opening", "chest_01"].iter().all(|n| opens(n)));
        assert!(!["outdoor_fan", "navigated", "wheel", "", "orchestra"].iter().any(|n| opens(n)));
    }
    #[test]
    fn the_file_can_be_read_again() {
        let mut t = track("a", "b", false, 0);
        t.keys.push(Key { t: 3.0, pos: Vec3::X, ..Key::REST });
        t.keys.push(Key { t: 4.0, pos: Vec3::X, ..Key::REST });
        let v: toml::Table = file(&[t]).parse().unwrap();
        let t = v["track"][0].as_table().unwrap();
        assert!(!t.contains_key("turn") && !t.contains_key("size"));
        assert_eq!(t["pos"].as_array().unwrap().len(), 8, "what stays the same is said once");
    }
    #[test]
    fn a_camera_keeps_its_horizon() {
        let mut t = track("cam", "fly", false, 0);
        t.keys[1].turn = Quat::from_rotation_z(-0.5);
        let v: toml::Table = flight(&t, Vec3::Y, Vec3::NEG_Z, Vec3::Y, 40.0).parse().unwrap();
        let k = v["shot"][0]["key"].as_array().unwrap();
        assert_eq!(k.len(), 11);
        // Nach rechts gekippt, wie `cam.roll` es zählt: um die Blickrichtung
        assert!((k[10]["roll"].as_float().unwrap() - 28.65).abs() < 0.1, "{}", k[10]["roll"]);
        assert_eq!(k[10]["pos"][0].as_integer(), Some(1));
    }
}
