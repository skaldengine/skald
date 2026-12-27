#[path = "starters.rs"]
mod starters;

use super::{Editor, Project};
use serde_json::{Value, json};
use std::fs::{self, File};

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
fn the_editor_answers_about_the_running_game_without_a_graphics_card() {
    let open = Project::pile("asked");
    let mut editor = open.editor(&json!([{"settle": 60}, {"scene": "pile"}, {"await": "Claude: End"}]));
    let says = |line: &str| open.works(&format!("--as Claude {line}"));
    let refused = |line: &str| open.skald(&format!("--as Claude {line}")).unwrap_err();
    let at = || says("query box")["entities"][0]["pos"][0].as_f64().unwrap();
    editor.until("the scene", || says("editor state")["scene"] == "pile");
    let state = says("state");
    assert_eq!((&state["scene"], &state["paused"]), (&json!("pile"), &json!(true)), "{state}");
    let seen = says("describe");
    assert!(seen["visible"].to_string().contains("box: "), "{seen}");
    assert_eq!(at(), 1.0);

    says("editor play");
    editor.until("the game", || says("state")["paused"] == false);
    says("eval world:find('box').pos=v3(3,0,0)");
    assert_eq!(at(), 3.0);
    let heard = says("press use --frames 2")["keys"]["use"].to_string();
    assert!(heard.contains("nobody took it: no script of the game asks for it"), "{heard}");
    let picture = refused("look");
    assert!(picture.contains("needs a graphics card") && picture.contains("skald describe"), "{picture}");
    assert!(refused("quit").contains("--script"));
    says("editor stop");
    editor.until("the end", || says("editor state")["playing"] == "no");
    assert_eq!(at(), 1.0);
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

const GUARD: &str = r#"
[[object]]
name = "guard"
character = "wanderer"
pos = [-2, 0, 15]
ground = true
mind = { is = "guard", team = "ruin", route = [[-2, 0, 15], [3, 0, 16]], set = { attacks = [
  { clip = "stand", damage = 5, reach = [0, 1.3] },
] } }
"#;

pub fn without_a_card(p: &Project) -> Editor {
    let log = p.0.parent().unwrap().join("dev.txt");
    let to = File::create(&log).unwrap();
    let mut c = p.command(env!("CARGO_BIN_EXE_skald"));
    c.args(["dev", "--headless", "--no-gpu"]);
    let child = c.stdout(to.try_clone().unwrap()).stderr(to).spawn().unwrap();
    let mut dev = Editor { child, log };
    dev.until("the dev mode takes commands", || p.0.join("cache/dev.json").exists());
    dev
}

#[test]
fn a_game_answers_in_words_without_a_graphics_card() {
    let place = Project::new("unseen");
    place.works("new tower");
    let tower = Project(place.0.join("tower"), place.1.clone());
    let scene = format!("nav = {{ area = [-8, 8, 10, 26] }}\n{}{GUARD}", tower.read("scenes/start.toml"));
    fs::write(tower.0.join("scenes/start.toml"), &scene).unwrap();
    let mut dev = without_a_card(&tower);

    let state = tower.works("state");
    assert!(state["card"].as_str().unwrap().contains("--no-gpu") && state["fps"].is_null(), "{state}");
    assert_eq!(state["error"], Value::Null, "{state}");
    let seen = tower.works("describe");
    let visible = seen["visible"].to_string();
    assert!(["terrain: ", "hero: ", "guard: ", "column_left: "].iter().all(|n| visible.contains(n)), "{seen}");
    assert!(seen["picture"].as_str().unwrap().contains("no graphics card"), "{seen}");
    assert!((5.0..95.0).contains(&seen["sky_percent"].as_f64().unwrap()), "{seen}");
    let wrong = tower.works("inspect");
    assert!(wrong["not_checked"].as_str().unwrap().contains("flicker"), "{wrong}");
    assert!(wrong["checked"]["visible"].as_u64().unwrap() > 3, "{wrong}");

    let before = tower.works("query guard");
    tower.works("step --seconds 4");
    assert_ne!(tower.works("query guard"), before);
    let why = tower.works("ai why guard");
    assert!(why["why"][0].as_str().is_some_and(|w| w.starts_with("guard")), "{why}");
    for line in ["ai squads", "ai show paths", "anim explain hero", "story", "query", "perf cpu", "eval return(2+3)"] {
        tower.works(line);
    }
    for (line, instead) in [("look", "skald describe"), ("variants env.fog 0.1,0.2", "skald set")] {
        let error = tower.skald(line).unwrap_err();
        assert!(error.contains("needs a graphics card") && error.contains(instead), "{line}: {error}");
    }

    fs::write(tower.0.join("scenes/start.toml"), scene.replace("pos = [1.2, 0, 21]", "pos = [2.5, 0, 20]")).unwrap();
    let change = tower.works("change");
    assert!(change["picture"].as_str().unwrap().contains("--no-gpu"), "{change}");
    assert_eq!(change["errors"], json!([]), "{change}");
    tower.works("quit");
    dev.until("the end", || !tower.0.join("cache/dev.json").exists());
}
