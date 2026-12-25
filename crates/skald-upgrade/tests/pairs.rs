mod help;

use help::{ENGINE, GAME, after, root};
use skald_upgrade::{Files, files, plan};
use std::path::Path;

fn text(files: &Files) -> String {
    let one = |(name, bytes): (&String, &Vec<u8>)| format!("==== {name}\n{}", String::from_utf8_lossy(bytes));
    files.iter().map(one).collect()
}
fn read(dir: &Path) -> Files {
    let mut all = files(dir).unwrap();
    all.values_mut().for_each(|v| *v = String::from_utf8_lossy(v).replace("\r\n", "\n").into_bytes());
    all
}

#[test]
fn every_rule_turns_its_files_into_the_new_form() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pairs");
    let mut wrong = vec![];
    for case in std::fs::read_dir(dir).unwrap().map(|d| d.unwrap().path()) {
        let mut before = read(&case.join("before"));
        before.insert("game.toml".into(), GAME.into());
        let done = plan(&before, ENGINE, true).unwrap_or_else(|e| panic!("{}: {e:#}", case.display()));
        let have = after(&before, &done);
        let again = plan(&have, ENGINE, true).unwrap();
        assert!(again.changes.is_empty(), "{}: a second run changes something", case.display());
        let mut want = read(&case.join("after"));
        want.insert("game.toml".into(), format!("engine = \"{ENGINE}\"\nformat = 2\n{GAME}").into());
        let look = std::fs::read_to_string(case.join("look.txt")).unwrap_or_default().replace("\r\n", "\n");
        let told: String = done.look_at.iter().map(|l| format!("{}:{}: {}\n", l.file, l.line, l.why)).collect();
        if have != want || told != look {
            let name = case.file_name().unwrap().to_string_lossy();
            let (have, want) = (text(&have), text(&want));
            wrong.push(format!("######## {name}\n{have}{told}\n-------- instead of\n{want}{look}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn without_objects_only_the_version_changes() {
    let mut before = Files::from([("game.toml".into(), b"title = \"T\"\r\nstart = \"a\"\r\n".to_vec())]);
    before.insert("scenes/a.toml".into(), b"[[entity]]\nname = \"a\"\n".to_vec());
    let done = plan(&before, ENGINE, false).unwrap();
    assert_eq!(done.changes.len(), 1);
    assert_eq!(done.changes[0].after, b"engine = \"0.9.0\"\r\ntitle = \"T\"\r\nstart = \"a\"\r\n");
    assert!(plan(&after(&before, &done), ENGINE, false).unwrap().changes.is_empty());
    before.insert("game.toml".into(), b"engine = \"1.0.0\"\n".to_vec());
    let newer = plan(&before, ENGINE, true).unwrap();
    assert!(newer.changes.is_empty() && newer.look_at[0].why.contains("newer"));
}

#[test]
fn a_hand_in_the_new_form_keeps_its_meaning() {
    let mut game = read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/pairs/hands/before"));
    game.insert("game.toml".into(), format!("engine = \"{ENGINE}\"\nformat = 2\n{GAME}").into());
    let done = plan(&game, ENGINE, true).unwrap();
    assert!(done.changes.is_empty() && done.look_at.is_empty(), "{done:?}");
}

#[test]
fn line_ends_and_the_mark_of_windows_stay() {
    let scene = "\u{feff}# Hall\r\n[[entity]]\r\nmodel = \"a\"\r\nmass = 2\r\n";
    let before = Files::from([("game.toml".into(), GAME.into()), ("scenes/start.toml".into(), scene.into())]);
    let have = after(&before, &plan(&before, ENGINE, true).unwrap());
    let want = scene.replace("entity", "object").replace("mass", "body.mass");
    assert_eq!(String::from_utf8_lossy(&have["scenes/start.toml"]), want);
}

#[test]
fn every_scene_and_script_of_the_repository_is_converted_with_its_comments() {
    let mut games = vec![root().join("tests/lab")];
    let kinds = std::fs::read_dir(root().join("crates/skald-start/games")).unwrap();
    games.extend(kinds.map(|d| d.unwrap().path()).filter(|d| d.join("game.toml").exists()));
    for game in games {
        let before = files(&game).unwrap();
        let done = plan(&before, ENGINE, true).unwrap_or_else(|e| panic!("{}: {e:#}", game.display()));
        let all = after(&before, &done);
        let old = ["[[entity]]", "[[prefab]]", "[[light]]", "[[vehicle]]"];
        for (file, bytes) in all.iter().filter(|(f, _)| f.starts_with("scenes/") || f.starts_with("prefabs/")) {
            let text = String::from_utf8_lossy(bytes).replace('\r', "");
            let left = old.iter().find(|o| text.contains(*o));
            assert!(left.is_none(), "{}/{file} still has {left:?}", game.display());
            let table: toml::Table = text.parse().unwrap();
            let things = ["object", "place"].iter().filter_map(|k| table.get(*k)?.as_array()).flatten();
            let part = things.filter_map(|t| t.as_table()).find(|t| t.contains_key("parts") || t.contains_key("mass"));
            assert!(part.is_none(), "{}/{file} still has {part:?}", game.display());
        }
        for l in &done.look_at {
            println!("{}/{}:{}: {}", game.display(), l.file, l.line, l.why);
        }
        assert!(done.look_at.iter().all(|l| !l.why.contains("got lost")), "{}", game.display());
        assert!(plan(&all, ENGINE, true).unwrap().changes.is_empty(), "{}", game.display());
    }
}
