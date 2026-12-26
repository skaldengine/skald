use super::{GROUPS, all, help, line::Line};
use crate::mcp;
use serde_json::{Value, json};
use skald_edit::actions::{Effect, Kind};

fn line(words: &[&str]) -> Line {
    Line::read(words.iter().map(|w| w.to_string()))
}

#[test]
fn every_command_is_on_the_command_line_and_in_mcp() {
    let tools = mcp::list();
    for a in all() {
        let (group, name) = a.name.split_once('.').unwrap();
        assert!(GROUPS.contains(&group), "{group}");
        let line = line(&[group, name, "start", "--help"]);
        assert!(line.is_ours(|scene| scene == "start") && line.asks_for_help(), "{}", a.name);
        assert_eq!(line.action().unwrap().name, a.name);
        let text = line.help().unwrap();
        assert!(text.starts_with(&help::spoken(a.name)) && text.contains(a.help), "{text}");
        assert_eq!(text.contains("--dry"), a.effect == Effect::Changes, "{}", a.name);

        let tool = tools.iter().find(|t| t["name"] == group).unwrap_or_else(|| panic!("no tool {group}"));
        let schema = &tool["inputSchema"];
        assert!(schema["properties"]["do"]["enum"].as_array().unwrap().contains(&json!(name)), "{}", a.name);
        assert!(tool["description"].as_str().unwrap().contains(&help::signature(a)), "{}", a.name);
        for arg in a.all_args() {
            let shown = match (arg.flag, arg.kind) {
                (true, _) => format!("--{}", arg.name),
                (false, Kind::Pairs) => "KEY=VALUE".into(),
                _ => arg.name.to_uppercase(),
            };
            assert!(text.contains(&shown) && text.contains(arg.help), "{}: {shown}\n{text}", a.name);
            assert!(schema["properties"][arg.name]["description"].is_string(), "{}: {}", a.name, arg.name);
            assert!(!["game", "help", "do"].contains(&arg.name), "{} is taken", arg.name);
        }
    }
    for group in GROUPS {
        let all = tools.iter().filter(|t| t["name"] == *group).count();
        assert_eq!(all, 1, "one tool for {group}");
        assert!(help::overview().contains(group) && help::group(group).contains("--help"), "{group}");
    }
}
#[test]
fn the_line_finds_its_own_words() {
    let is_scene = |name: &str| name == "start";
    let cases: [(&[&str], bool); 23] = [
        (&["object", "move", "a", "--game", "duel"], true),
        (&["--game=duel", "object"], true),
        (&["--validate", "component", "list"], true),
        (&["edit", "undo"], true),
        (&["git", "back", "last"], true),
        (&["edit"], false),
        (&["edit", "list", "--since", "4"], true),
        (&["editor", "select", "a"], true),
        (&["edit", "--scene", "start"], false),
        (&["scene", "list", "start"], true),
        (&["scene", "format", "start", "--dry"], true),
        (&["scene", "split", "start", "--lines", "20"], true),
        (&["scene", "split", "--scene", "start", "--max", "20"], false),
        (&["scene", "list"], false),
        (&["scene", "list", "lamp"], false),
        (&["scene", "new", "mill"], true),
        (&["scene", "rename", "start", "mill"], true),
        (&["file", "move", "scene:start", "mill"], true),
        (&["look", "--at", "object"], false),
        (&["land", "add", "lake", "1,2"], true),
        (&["land", "map", "--show", "plants"], false),
        (&["land"], false),
        (&["moves", "rename", "run", "sprint"], true),
    ];
    for (words, ours) in cases {
        assert_eq!(line(words).is_ours(is_scene), ours, "{words:?}");
    }
    let named = line(&["object", "--game", "duel", "list"]);
    assert_eq!((named.game.as_deref(), named.words.len()), (Some("duel"), 2));
    let wrong = line(&["object", "mvoe", "a"]).action().err().unwrap().to_string();
    let near = "there is no command 'skald object mvoe', did you mean 'skald object move'?";
    assert!(wrong.starts_with(near) && wrong.ends_with("'skald object' lists all of them"), "{wrong}");
    for words in [["file", "rename", "a", "b"], ["scene", "rename", "a", "b"]] {
        let wrong = line(&words).action().err().unwrap().to_string();
        assert!(wrong.contains("did you mean 'skald file move'?"), "{wrong}");
    }
}
#[test]
fn hints_come_from_the_effect() {
    let tools = mcp::list();
    let hints = |name: &str| tools.iter().find(|t| t["name"] == name).unwrap()["annotations"].clone();
    for group in GROUPS {
        let changes = super::in_group(group).any(|a| a.effect == Effect::Changes);
        let reads = super::in_group(group).all(|a| a.effect == Effect::Reads);
        let expected = json!({"readOnlyHint": reads, "destructiveHint": changes, "openWorldHint": false});
        assert_eq!(hints(group), expected, "{group}");
    }
    let what = |name: &str| {
        let tool = tools.iter().find(|t| t["name"] == name).unwrap();
        tool["inputSchema"]["properties"]["what"]["type"].clone()
    };
    assert_eq!((what("object"), what("component")), (json!(["string", "array"]), Value::from("string")));
}
