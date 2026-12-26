use super::Project;
use serde_json::json;

#[test]
fn an_agent_plays_in_the_editor_and_keeps_what_it_changed() {
    let open = Project::pile("plays");
    let mut editor = open.editor(&json!([{"settle": 60}, {"scene": "pile"}, {"await": "Claude: End"}]));
    let says = |line: &str| open.works(&format!("--as Claude {line}"));
    let refused = |line: &str| open.skald(&format!("--as Claude {line}")).unwrap_err();
    let plays = |is: &str| says("editor state")["playing"] == is;
    editor.until("the scene", || says("editor state")["scene"] == "pile");
    assert!(refused("editor pause").contains("skald editor play"));

    assert_eq!(says("editor play")["playing"], "yes");
    editor.until("the game", || plays("yes"));
    assert!(refused("editor keep").contains("skald editor stop"));
    assert!(refused("scene new other").contains("Stop it"));
    says("object set box pos 5;0;0 --scene pile");
    says("pause");
    editor.until("the pause", || plays("paused"));
    assert_eq!(says("editor step --seconds 0.5")["frames"], 30);
    says("resume");
    editor.until("the game goes on", || plays("yes"));
    says("editor stop");
    editor.until("the end", || plays("no"));

    let changes = says("editor changes")["changes"].clone();
    assert_eq!((&changes[0]["nr"], &changes[0]["object"]), (&json!(1), &json!("box")), "{changes}");
    assert!(refused("editor keep 7").contains("from 1 to 1"));
    assert_eq!(says("editor keep 1")["kept"], 1);
    editor.until("the file", || open.read("scenes/pile.toml").contains("pos = [5, 0, 0]"));
    assert!(refused("editor discard").contains("no changes"));

    assert!(refused("editor run edit.group").contains("skald object group"));
    assert_eq!(says("editor run view.top")["ran"], "view.top");
    assert!(refused("editor run file.save").contains("stays with the human"));
    says("edit begin End");
    editor.ends_well();
}

#[test]
fn who_wants_to_be_asked_is_asked_before_a_model_is_made() {
    let open = Project::cellar("gate");
    open.agents("review = \"ask\"\n");
    let line = "model new box --like crate --px 256";
    let mut editor = open.editor(&json!([
        {"settle": 60}, {"await": format!("Claude wants to: Run: {line}")}, {"wait": 5},
        {"click": {"element": "Allow", "kind": "button"}}, {"await": format!("Done: Run: {line}")},
        {"await": "Claude: End"},
    ]));
    let says = |line: &str| open.works(&format!("--as Claude {line}"));
    let answer = says(line);
    assert_eq!(answer["review"], "waiting", "{answer}");
    assert!(!open.0.join("models/box.skraw").exists());
    let refused = open.skald("--as Claude data new quest mill --dry");
    assert!(refused.is_ok(), "{refused:?}");
    editor.until("the model", || open.0.join("models/box.skraw").exists());
    assert_eq!(says("model list crate")["crate"].is_string(), true);
    says("edit begin End");
    editor.ends_well();
}
