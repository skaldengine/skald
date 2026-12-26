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
        {"panel": "review"}, card(false), {"key": "Ctrl+Z"}, {"wait": 5}, card(true),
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
