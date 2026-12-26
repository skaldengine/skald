use super::Project;
use serde_json::json;
use std::fs;

#[test]
fn a_waiting_change_is_seen_in_the_scene_before_the_yes() {
    let open = Project::pile("preview");
    open.agents("review = \"ask\"\n");
    let lines = ["object set box pos 5;0;0 --scene pile", "object set box pos 9;0;0 --scene pile"];
    let label = open.works(&format!("{} --dry", lines[0]))["undo"].as_str().unwrap().to_string();
    let x = |is: u32| json!({"eval": {"code": "return world:find('box').pos.x", "is": is}});
    let click = |name: &str| json!({"click": {"element": name, "kind": "button"}});
    let on = |name: &str| json!({"check": {"element": name, "kind": "button", "on": true}});
    let gone = json!({"check": {"element": "Accept the preview", "kind": "button", "gone": true}});
    let mut editor = open.editor(&json!([
        {"settle": 60}, {"scene": "pile"}, {"panel": "review"}, {"await": label},
        {"wait": 5}, x(1), click("Preview p1"), {"wait": 20}, on("After"), x(5),
        click("Before"), {"wait": 20}, on("Before"), x(1),
        {"run": "review.compare"}, {"wait": 20}, on("After"), x(5),
        click("End the preview"), {"wait": 20}, &gone, x(1),
        {"run": "review.compare"}, {"wait": 20}, x(5),
        click("Accept the preview"), {"wait": 20}, &gone, x(5),
        {"await": "Claude: Three"}, click("Preview p2"), {"wait": 20}, x(9),
        click("Reject the preview"), {"wait": 20}, &gone, x(5), {"await": "Claude: End"},
    ]));
    let says = |line: &str| open.works(&format!("--as Claude {line}"));
    let state = |id: &str| says(&format!("edit proposal {id}"))["state"].clone();
    assert_eq!(says(lines[0])["review"], "waiting");
    editor.until("the yes", || state("p1") == "accepted");
    assert!(open.read("scenes/pile.toml").contains("pos = [5, 0, 0]"));
    says(lines[1]);
    says("edit begin Three");
    editor.until("the no", || state("p2") == "rejected");
    assert!(open.read("scenes/pile.toml").contains("pos = [5, 0, 0]"));
    says("edit begin End");
    editor.ends_well();
}

#[test]
fn packages_versions_and_builds_wait_for_the_human() {
    let open = Project::cellar("permits");
    open.works("package new posts");
    let asks = |what: &str| json!({"await": format!("Claude wants to: {what}")});
    let still = json!({"wait": 5});
    let click = |name: &str| json!({"click": {"element": name, "kind": "button"}});
    let mut editor = open.editor(&json!([
        {"settle": 60},
        asks("Add the package posts"), &still, click("Allow"), {"await": "Done: Add the package posts"},
        asks("Build the finished game"), &still, click("Refuse"),
        asks("Begin to keep versions of the game"), &still, click("Allow"),
        {"await": "Claude: Off"}, {"run": "review.off"}, {"await": "Claude: End"},
    ]));
    let says = |line: &str| open.works(&format!("--as Claude {line}"));
    let state = |id: &str| says(&format!("edit proposal {id}"))["state"].clone();
    let waits = |line: &str, id: &str| {
        let answer = says(line);
        assert_eq!((&answer["review"], &answer["proposal"]), (&json!("waiting"), &json!(id)), "{line}: {answer}");
    };
    let before = open.read("game.toml");
    waits("package add posts", "p1");
    editor.until("the package", || state("p1") == "accepted");
    let answer = says("edit proposal p1");
    assert_eq!(answer["answer"]["changed"][0]["key"], "packages.posts", "{answer}");
    assert!(!before.contains("posts") && open.read("game.toml").contains("posts"));

    waits("build", "p2");
    editor.until("the refusal", || state("p2") == "rejected");
    assert!(!open.0.join("dist").exists());

    waits("git start --name Test", "p3");
    editor.until("the first version", || state("p3") == "accepted");
    assert!(open.0.join(".git").exists());

    says("edit begin Off");
    let agents = open.user().join("Skald/agents.toml");
    let is_off = || fs::read_to_string(&agents).is_ok_and(|text| text.contains("review = \"off\""));
    editor.until("the review is off", is_off);
    fs::write(open.0.join("scenes/more.toml"), "# more\n").unwrap();
    let kept = says("git keep Second");
    assert!(kept.get("review").is_none_or(|r| r != "waiting") && kept["version"]["version"].is_string(), "{kept}");
    says("edit begin End");
    editor.ends_well();
}
