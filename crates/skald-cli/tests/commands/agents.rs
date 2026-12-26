use super::Project;
use serde_json::json;
use std::fs;

#[test]
fn the_name_of_an_agent_arrives_in_the_editor() {
    let line = "object set taxi pos 5;0;-12 --scene street";
    let label = Project::streets("named").works(&format!("{line} --dry"))["undo"].clone();
    let open = Project::cellar("names");
    let step = |by: &str| json!({"check": {"element": label, "kind": "row", "inside": "History", "by": by}});
    let card = |gone: bool| json!({"check": {"element": "Claude", "kind": "text", "inside": "Review", "gone": gone}});
    let editor = open.editor(&json!([
        {"settle": 60}, {"await": format!("Claude: {}", label.as_str().unwrap())},
        {"panel": "history"}, step("agent"),
        {"panel": "review"}, card(false), {"key": "Ctrl+Z"}, {"await": "Nothing of yours to undo"}, card(false),
        {"run": "review.back"}, {"wait": 5}, card(true),
    ]));
    open.add_streets();
    open.works(&format!("--as Claude {line}"));
    editor.ends_well();
}

#[test]
fn an_agent_is_told_what_becomes_of_its_changes() {
    let [move_it, turn_it] = ["pos 5;0;-12", "rot 45;0;0"].map(|v| format!("object set taxi {v} --scene street"));
    let alone = Project::streets("told");
    let label = |line: &str| alone.works(&format!("{line} --dry"))["undo"].as_str().unwrap().to_string();
    let toasts = [&move_it, &turn_it].map(|line| json!({"await": format!("Claude: {}", label(line))}));
    assert_eq!(alone.works(&format!("--as Claude {move_it}"))["review"], "none");
    assert!(alone.works("--as Claude edit begin Warmer")["warnings"][0].as_str().unwrap().contains("neither"));

    let open = Project::cellar("tells");
    let mut editor = open.editor(&json!([
        {"settle": 60}, toasts[0], {"panel": "review"},
        {"check": {"element": "Warmer", "kind": "text", "inside": "Review"}},
        {"run": "review.back"}, {"wait": 5}, {"key": "Ctrl+S"}, {"wait": 5}, {"run": "review.off"}, toasts[1],
    ]));
    open.add_streets();
    let before = open.streets_now();
    assert_eq!(open.works("--as Claude edit begin Warmer")["task"], "Warmer");
    assert_eq!(open.works(&format!("--as Claude {move_it}"))["review"], "open");
    let agents = open.user().join("Skald/agents.toml");
    let is_off = || fs::read_to_string(&agents).is_ok_and(|text| text.contains("review = \"off\""));
    editor.until("the review is off", is_off);
    assert_eq!(open.streets_now(), before);
    assert_eq!(open.works(&format!("--as Claude {turn_it}"))["review"], "none");
    editor.ends_well();
}

#[test]
fn a_change_waits_until_the_human_says_yes() {
    let lines = ["object set taxi pos 5;0;-12 --scene street", "object set taxi rot 45;0;0 --scene street"];
    let alone = Project::streets("asks_alone");
    let asks = |line: &str| {
        let label = alone.works(&format!("{line} --dry"))["undo"].as_str().unwrap().to_string();
        json!({"await": format!("Claude asks: {label}")})
    };
    let second = asks(lines[1]);
    lines.iter().for_each(|line| drop(alone.works(line)));

    let open = Project::cellar("asks");
    open.agents("review = \"ask\"\n");
    let mut editor = open.editor(&json!([
        {"settle": 60}, second, {"panel": "review"},
        {"check": {"element": "Accept p1", "kind": "button", "inside": "Review"}},
        {"run": "review.keep"}, {"await": "Claude: Third"}, {"wait": 5}, {"run": "review.back"}, {"await": "Claude: Done"},
    ]));
    open.add_streets();
    let before = open.streets_now();
    let says = |line: &str| open.works(&format!("--as Claude {line}"));
    let state = |id: &str| says(&format!("edit proposal {id}"))["state"].clone();
    let first = says(lines[0]);
    assert_eq!((&first["review"], &first["proposal"]), (&json!("waiting"), &json!("p1")));
    assert_eq!(first["changed"][0]["key"], "pos");
    assert!(state("p1") == "waiting" && open.streets_now() == before);
    says(lines[1]);
    editor.until("both changes", || state("p2") == "accepted");
    assert_eq!((state("p1"), open.streets_now()), (json!("accepted"), alone.streets_now()));

    let file = says("file delete scenes/village.toml");
    assert_eq!((&file["review"], &file["proposal"]), (&json!("waiting"), &json!("p3")));
    says("edit begin Third");
    editor.until("the refusal", || state("p3") == "rejected");
    assert_eq!(open.streets_now(), alone.streets_now());
    says("edit begin Done");
    editor.ends_well();
}

#[test]
fn without_an_editor_an_agent_says_yes_to_a_large_deletion() {
    let p = Project::streets("large");
    let boxes = |n: usize| (0..n).map(|i| format!("[[object]]\nname = \"box_{i}\"\n\n")).collect::<String>();
    fs::write(p.0.join("scenes/many.toml"), boxes(24)).unwrap();
    let refused = |line: &str| p.skald(&format!("--as Claude {line}")).unwrap_err();
    p.works("--as Claude object delete box_1 box_2 --scene many");
    let error = refused("object delete * --scene many");
    assert!(error.contains("22 objects") && error.contains("--yes"), "{error}");
    p.works("--as Claude object delete * --scene many --yes");
    assert!(refused("file delete scene:many").contains("--yes"));
    p.works("--as Claude file delete scene:many --yes");
    assert!(!p.0.join("scenes/many.toml").exists());
}

#[test]
fn an_agent_overwrites_nothing_it_has_not_seen() {
    let open = Project::cellar("news");
    let mut editor = open.editor(&json!([
        {"settle": 60}, {"await": "Claude: Seen"}, {"wait": 5},
        {"check": {"element": "2 agents", "kind": "button"}},
        {"run": "review.pause"}, {"await": "Claude: End"},
    ]));
    open.add_streets();
    let line = |by: &str, x: u32, more: &str| format!("--as {by} object set taxi pos {x};0;-12 --scene street{more}");
    let says = |line: &str| open.works(&format!("--as Claude {line}"));
    let first = says("object get taxi --scene street");
    assert!(first["rev"].is_number() && first.get("news").is_none(), "{first}");

    open.works(&line("Codex", 5, ""));
    let error = open.skald(&line("Claude", 6, "")).unwrap_err();
    assert!(error.contains("changed_meanwhile: pos of taxi") && error.contains("Codex"), "{error}");
    let read = says("object get taxi --scene street");
    assert!(read["news"][0].as_str().unwrap().starts_with("Codex: taxi pos"), "{read}");
    assert!(open.works(&line("Claude", 6, "")).get("news").is_none());
    assert!(open.skald(&line("Codex", 7, "")).unwrap_err().contains("--over"));
    open.works(&line("Codex", 7, " --over"));

    let state = says("editor state");
    assert_eq!((&state["scene"], &state["review"]), (&json!("start"), &json!("after")));
    assert_eq!(says("editor select crate")["selected"], json!(["crate"]));
    assert_eq!(says("editor state")["selected"], json!(["crate"]));
    let all = says("edit list --since 0");
    assert!(all["happened"].as_array().unwrap().len() >= 4, "{all}");

    says("edit begin Seen");
    let refuses = || open.skald(&line("Claude", 8, " --over")).is_err_and(|e| e.contains("paused"));
    editor.until("the pause", refuses);
    says("object get taxi --scene street");
    says("edit begin End");
    editor.ends_well();
}
