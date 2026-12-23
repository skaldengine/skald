//! Pinselstriche in die Datei des Landes schreiben: ans Ende einer passenden Schicht `strokes`, sonst in eine neue.
use super::{Dab, Mode, Set};
use crate::{beside, editor::Cx, viewport::short};
use anyhow::{Result, ensure};
use skald_edit::{Info, Item, Project, Value, json};

/// Kann mit dieser Einstellung überhaupt gemalt werden?
pub fn ready(cx: &Cx, s: &Set) -> Result<()> {
    ensure!(!cx.ed.docs.beside_files("land").is_empty(), "This scene has no landscape to shape");
    ensure!(s.mode != Mode::Paint || !s.ground.is_empty(), "Choose the ground first, on the left of the picture");
    Ok(())
}
pub fn stroke(cx: &mut Cx, s: &Set, dabs: &[Dab]) -> Result<()> {
    let files = cx.ed.docs.beside_files("land");
    let p = &mut cx.ed.docs.p;
    let layers: Vec<Info> = files.iter().flat_map(|f| p.list(f)).filter(|i| i.key == "layer").collect();
    let home = home(p, &layers, s);
    let new = rows(dabs);
    p.transact(title(s.mode), |p| match home {
        Some(i) => {
            let old = p.get(i, "rows").and_then(|r| r.as_str().map(String::from)).unwrap_or_default();
            p.set(i, "rows", json!(format!("{}{new}", ended(&old))))
        }
        None => {
            let mut v = json!({ "kind": "strokes", "mode": s.mode.word() });
            if s.mode == Mode::Paint {
                v["ground"] = s.ground.as_str().into();
            }
            if s.mode == Mode::Plants && !s.kind.is_empty() {
                v["kinds"] = json!([s.kind]);
            }
            v["rows"] = new.into();
            beside::add(p, &files, "layer", v).map(drop)
        }
    })
}
fn title(m: Mode) -> &'static str {
    match m {
        Mode::Raise => "Shape the ground",
        Mode::Flatten => "Even the ground out",
        Mode::Smooth => "Smooth the ground",
        Mode::Paint => "Paint the ground",
        Mode::Plants => "Change the growth",
    }
}
/// Die letzte Schicht, die dasselbe tut. Nach ihr darf nichts kommen, was sich mit ihr überdeckt: Die Reihenfolge zählt
fn home(p: &Project, layers: &[Info], s: &Set) -> Option<Item> {
    for i in layers.iter().rev() {
        let v = p.values(i.id)?;
        let word = |k: &str| v.get(k).and_then(|w| w.as_str()).unwrap_or_default();
        let painted = word("kind") == "strokes";
        let mode = if v.get("mode").is_some() { word("mode") } else { "raise" };
        let whole = v.get("where").is_none() && v.get("off").is_none_or(|o| o == false) && v.get("strength").is_none();
        if painted && mode == s.mode.word() && whole {
            let same = match s.mode {
                Mode::Paint => word("ground") == s.ground,
                Mode::Plants => kinds(v).join(" ") == s.kind,
                _ => true,
            };
            if same {
                return Some(i.id.into());
            }
        }
        // Eine andere Form, ein anderer Boden: Was danach gemalt wird, gehört darüber
        let shapes = !painted || matches!(mode, "raise" | "flatten" | "smooth");
        if s.mode.shapes() && shapes || s.mode == Mode::Paint && painted && mode == "paint" {
            return None;
        }
    }
    None
}
fn kinds(v: &Value) -> Vec<&str> {
    v.get("kinds").and_then(|k| k.as_array()).into_iter().flatten().filter_map(|k| k.as_str()).collect()
}
fn ended(old: &str) -> String {
    let old = old.trim_end();
    if old.is_empty() { String::new() } else { format!("{old}\n") }
}
/// x z Radius Stärke Höhe, in Spalten
fn rows(dabs: &[Dab]) -> String {
    let one = |d: &Dab| {
        let tenth = |v: f32| short((v * 10.0).round() / 10.0);
        let level = d.level.map(|l| format!(" {:>7}", short(l))).unwrap_or_default();
        format!("{:>7} {:>7} {:>5} {:>5}{level}\n", tenth(d.x), tenth(d.z), tenth(d.radius), short(d.amount))
    };
    dabs.iter().map(one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn open(text: &str) -> (Project, Vec<Info>, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("skald_strokes_{}_{}", std::process::id(), text.len()));
        std::fs::create_dir_all(dir.join("lands")).unwrap();
        std::fs::write(dir.join("lands/v.toml"), text).unwrap();
        let mut p = Project::new(dir.clone());
        p.open("lands/v.toml").unwrap();
        let l = p.list("lands/v.toml").into_iter().filter(|i| i.key == "layer").collect();
        (p, l, dir)
    }
    #[test]
    fn strokes_go_on_where_nothing_covers_them() {
        let (p, l, dir) = open(
            "[[layer]]\nkind = \"hills\"\n[[layer]]\nkind = \"strokes\"\nrows = \"1 2 3 4\"\n\
             [[layer]]\nkind = \"strokes\"\nmode = \"paint\"\nground = \"mud\"\nrows = \"1 2 3 4\"\n",
        );
        let of = |mode, ground: &str| home(&p, &l, &Set { mode, ground: ground.into(), ..Default::default() });
        assert_eq!(of(Mode::Raise, ""), Some(l[1].id.into()));
        assert_eq!(of(Mode::Paint, "mud"), Some(l[2].id.into()));
        assert_eq!((of(Mode::Paint, "snow"), of(Mode::Flatten, ""), of(Mode::Plants, "")), (None, None, None));
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn rows_stand_in_columns() {
        let d = Dab { x: 120.04, z: -40.0, radius: 12.0, amount: 0.667, level: None };
        assert_eq!(rows(&[d]), "    120     -40    12  0.67\n");
        let t = rows(&[Dab { level: Some(31.25), ..d }]);
        assert_eq!(t.trim_end().split_whitespace().last(), Some("31.25"));
        assert_eq!(ended("1 2\n\n"), "1 2\n");
    }
}
