use super::{Project, files, mcp::Agent};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

const OLD: &str = "[[entity]]\nname = \"crate\"\nmodel = \"cube\"\npos = [1, 0, 0]\n";

fn source(p: &Project) -> BTreeMap<PathBuf, Vec<u8>> {
    let is_made = |f: &Path| {
        let first = f.components().next().unwrap().as_os_str().to_string_lossy().into_owned();
        first.starts_with('.') || ["cache", "dist", "art"].contains(&first.as_str())
    };
    let all = files(&p.0).into_iter().map(|f| (f.strip_prefix(&p.0).unwrap().to_path_buf(), f));
    let all = all.filter(|(name, _)| !is_made(name) && !name.to_string_lossy().ends_with(".d.luau"));
    all.map(|(name, f)| (name, fs::read(f).unwrap())).collect()
}

#[test]
fn what_only_reads_leaves_the_game_as_it_is() {
    let p = Project::streets("still");
    fs::write(p.0.join("materials.toml"), "[wall]\ncolor = [0.5, 0.5, 0.5]\n").unwrap();
    p.skald("scene list").ok();
    let before = source(&p);
    let all: Value = serde_json::from_str(include_str!("still.json")).unwrap();
    for line in all["run"].as_array().unwrap().iter().map(|l| l.as_str().unwrap()) {
        let answer = p.skald(line);
        let now = source(&p);
        let other: Vec<_> = now.iter().filter(|(name, text)| before.get(*name) != Some(text)).map(|f| f.0).collect();
        assert!(other.is_empty() && now.len() == before.len(), "{line} changed {other:?}: {answer:?}");
    }
}

#[test]
fn nothing_that_writes_gets_past_ask_first() {
    let open = Project::pile("past");
    open.agents("review = \"ask\"\n");
    fs::write(open.0.join("scenes/old.toml"), OLD).unwrap();
    fs::write(open.0.join("scripts/old.luau"), "").unwrap();
    let click = |name: &str| json!({"click": {"element": name, "kind": "button"}});
    let old = "scene set --scene=old crate pos [4,0,0]";
    let mut editor = open.editor(&json!([
        {"settle": 60}, {"scene": "pile"},
        {"await": format!("Claude wants to: Run: {old}")}, {"wait": 5}, click("Allow"),
        {"await": format!("Done: Run: {old}")}, {"await": "Claude: End"},
    ]));
    let mut claude = Agent::new(&open, "Claude");
    editor.until("the scene", || open.works("--as Claude editor state")["scene"] == "pile");
    let before = source(&open);
    let set = json!({"do": "set", "thing": "crate", "key": "pos", "value": [4, 0, 0], "scene": "old"});
    let first = claude.calls("scene", set).unwrap();
    assert_eq!((&first["review"], &first["proposal"]), (&json!("waiting"), &json!("p1")), "{first}");
    editor.until("the old scene", || open.read("scenes/old.toml").contains("pos = [4, 0, 0]"));

    let waits = |answer: Value| assert_eq!(answer["review"], "waiting", "{answer}");
    let mut now = source(&open);
    now.insert("scenes/old.toml".into(), OLD.into());
    assert_eq!(now.keys().collect::<Vec<_>>(), before.keys().collect::<Vec<_>>());
    let before = source(&open);
    waits(claude.calls("place", json!({"what": "box", "near": "3;0;0", "apply": 1})).unwrap());
    waits(claude.calls("perf", json!({"what": "budget", "write": true})).unwrap());
    waits(claude.calls("land", json!({"do": "sketch", "sentence": "river from the north"})).unwrap());
    for line in [
        "place box --near 3;0;0 --apply 1",
        "scene delete crate --scene old",
        "text export de",
        "break cube --write",
        "shot -o scenes/seen.png",
    ] {
        waits(open.works(&format!("--as Claude {line}")));
    }
    let wrong = claude.calls("scene", json!({"do": "set", "thing": "crate", "scene": "old"})).unwrap_err();
    assert!(wrong.contains("skald help scene set"), "{wrong}");
    assert!(claude.calls("scene", json!({"do": "delete", "thing": "crate", "dry": true, "scene": "old"})).is_ok());
    assert!(claude.calls("scene", json!({"do": "get", "thing": "crate", "scene": "old"})).is_ok());
    let set = claude.calls("eval", json!({"code": "world:find('box').pos = v3(7, 0, 0)"})).unwrap();
    assert!(set.get("review").is_none(), "{set}");
    assert_eq!(source(&open), before);
    open.works("--as Claude edit begin End");
    editor.ends_well();
}

#[test]
fn what_a_command_wrote_stands_in_the_list_and_goes_back() {
    let open = Project::pile("listed");
    let line = "model new box --like crate --px 256";
    let button = |name: &str| json!({"element": name, "kind": "button", "inside": "Review"});
    let gone = |name: &str| json!({"check": {"element": name, "kind": "button", "inside": "Review", "gone": true}});
    let mut editor = open.editor(&json!([
        {"settle": 60}, {"scene": "pile"}, {"panel": "review"}, {"await": format!("Claude: Run: {line}")}, {"wait": 10},
        {"check": button("Accept Claude")}, {"check": button(&format!("Accept Run: {line}"))},
        {"await": "Claude: Look"}, {"click": button("Reject Claude")}, {"wait": 20}, gone("Reject Claude"),
        {"await": "Claude: End"},
    ]));
    let says = |line: &str| open.works(&format!("--as Claude {line}"));
    editor.until("the scene", || says("editor state")["scene"] == "pile");
    let before = source(&open);
    says(line);
    assert!(open.0.join("models/box.skraw").exists() && open.0.join("prefabs/box.toml").exists());
    says("edit begin Look");
    editor.until("the way back", || source(&open).keys().eq(before.keys()));
    says("edit begin End");
    editor.ends_well();
}

#[test]
fn a_command_for_an_old_scene_is_a_step_that_goes_back() {
    let (alone, open) = (Project::pile("oldalone"), Project::pile("oldopen"));
    let text = format!("remember = false\n\n{OLD}");
    for p in [&alone, &open] {
        fs::write(p.0.join("scenes/old.toml"), &text).unwrap();
        fs::write(p.0.join("scripts/old.luau"), "").unwrap();
    }
    let editor = open.editor(&json!([{"settle": 60}, {"await": "Claude: End"}]));
    let mut claude = Agent::new(&open, "Claude");
    for (line, key) in [
        ("scene set top remember true --scene old", "remember"),
        ("scene set crate pos 4;0;0 --scene old", "pos"),
        ("scene copy crate --scene old", ""),
        ("scene delete crate --scene old", ""),
    ] {
        let before = open.read("scenes/old.toml");
        let dry = open.works(&format!("--as Claude {line} --dry"));
        assert!(dry["undo"].is_string() && open.read("scenes/old.toml") == before, "{line}: {dry}");
        let (files, there) = (alone.works(line), open.works(&format!("--as Claude {line}")));
        assert_eq!((&there["changed"], &there["undo"]), (&files["changed"], &files["undo"]), "{line}");
        assert_eq!((&there["review"], &files["review"]), (&json!("open"), &Value::Null), "{line}");
        assert!(key.is_empty() || files["changed"][0]["key"] == key, "{line}: {files}");
        assert_eq!(open.read("scenes/old.toml"), alone.read("scenes/old.toml"), "{line}");
        assert_ne!(open.read("scenes/old.toml"), before, "{line}");
        open.works("--as Claude edit undo");
        assert_eq!(open.read("scenes/old.toml"), before, "{line}");
        fs::write(alone.0.join("scenes/old.toml"), &before).unwrap();
    }
    let set = json!({"do": "set", "thing": "top", "key": "remember", "value": true, "scene": "old"});
    let answer = claude.calls("scene", set).unwrap();
    assert!(answer["undo"].is_string() && answer.get("saved").is_none(), "{answer}");
    open.works("--as Claude edit undo");
    assert_eq!(open.read("scenes/old.toml"), text);
    open.works("--as Claude edit begin End");
    editor.ends_well();
}

#[test]
fn an_agent_reads_what_the_windows_show() {
    let open = Project::pile("windows");
    let mut editor = open.editor(&json!([{"settle": 60}, {"scene": "pile"}, {"await": "Claude: End"}]));
    editor.until("the scene", || open.works("--as Claude editor state")["scene"] == "pile");
    let words = |line: &str| open.works(line).as_str().unwrap().to_string();
    let all = words("--as Claude editor windows");
    assert!(all.contains("panel \"Hierarchy\"") && all.contains("row \"box\""), "{all}");
    open.works("--as Claude editor select box");
    let part = words("--as Claude editor windows --inside Inspector");
    assert!(part.contains("box") && !part.contains("panel \"Hierarchy\""), "{part}");
    let wrong = open.skald("--as Claude editor windows --inside Kitchen").unwrap_err();
    assert!(wrong.contains("the editor shows no 'Kitchen' now") && wrong.contains("Hierarchy"), "{wrong}");
    let blind = open.skald("--as Claude editor look").unwrap_err();
    assert!(blind.contains("skald editor windows"), "{blind}");
    let over_mcp = Agent::new(&open, "Claude").calls("editor", json!({"do": "windows", "inside": "Hierarchy"}));
    assert!(over_mcp.unwrap().to_string().contains("box"));
    open.works("--as Claude edit begin End");
    editor.ends_well();
}
