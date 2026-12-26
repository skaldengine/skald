use super::tools::tool;
use crate::{
    acts::{self, GROUPS, gate, help, in_group, words},
    tools,
};
use anyhow::{Context, Result};
use serde_json::{Map, Value, json};
use skald_core::files::Workspace;
use skald_edit::actions::{Action, Arg, Args, Effect, Kind, find};

const SCENE: &[&str] =
    &["list", "new", "get", "set", "add", "move", "delete", "copy", "prefab", "unpack", "split", "format"];

pub fn list() -> Vec<Value> {
    let one = |g: &&str| match *g {
        "scene" => scene(),
        "land" => land(),
        g => group(g),
    };
    GROUPS.iter().map(one).chain([assets()]).collect()
}
fn short<C: 'static>(action: &Action<C>) -> &'static str {
    action.name.split_once('.').map_or(action.name, |n| n.1)
}
fn group(group: &str) -> Value {
    let about = match group {
        "object" => {
            "Change the objects of a scene in its text files, comments and order stay. With 'in' the blocks of a menu \
             in screens/ instead: their paths are the addresses, 'with' takes kind and the other keys of a block, and \
             '/' means the options of the screen and preview.NAME its sample values."
        }
        "screen" => "Menus and displays in screens/. Their blocks are changed with the tool object and 'in'.",
        "component" => "What an object can have: model, light, body and the scripts of the game.",
        "prefab" => "Objects that stand in several places.",
        "data" => {
            "Every text file of the game that has no tool of its own: project settings in game.toml, keys, options, \
             sounds, quests, moves, sprites, zones and water of a scene, scripts. 'set' writes one value and leaves \
             the rest, 'new' begins something that already works."
        }
        "edit" => {
            "Take back steps of the editor and of these tools, and bundle your own: 'begin' says what you are about \
             to do, 'end' that it is done. Needs a running editor or dev mode."
        }
        "file" => {
            "The files of the game: who names one, and moving, copying and deleting them with every place that does, \
             or nothing. 'warnings' names what only you can decide."
        }
        "editor" => {
            "What the human sees in the open editor: what they have selected and did last, how your changes are \
             treated, showing them something, and playing the game there: play, pause, step, stop, then 'changes' \
             and 'keep'. 'commands' names the command for every button. Needs the open editor."
        }
        "moves" => "The movement graphs in moves/.",
        "cutscene" => "The cutscenes in cutscenes/.",
        "land" => "The landscapes in lands/.",
        "git" => {
            "Versions of the whole game, on this computer only: keep one, see what changed, go back. Going back keeps \
             what is there first, and nothing is uploaded."
        }
        _ => "The files of a scene.",
    };
    described(group, about, &in_group(group).collect::<Vec<_>>())
}
fn assets() -> Value {
    let about = "Models, surfaces and skies of Poly Haven, free for every use (CC0). 'search' with picture shows them. \
                 'add' loads one from the internet into the game.";
    let mut out = described("assets", about, &tools::assets::ALL.iter().collect::<Vec<_>>());
    out["annotations"]["openWorldHint"] = json!(true);
    out
}
fn described<C: 'static>(group: &str, about: &str, all: &[&'static Action<C>]) -> Value {
    let lines: Vec<String> = all.iter().map(|a| help::signature(a)).collect();
    let mut out = tool(group, &format!("{about}\n{}", lines.join("\n")), properties(all).into());
    out["inputSchema"]["required"] = json!(["do"]);
    out["inputSchema"]["additionalProperties"] = json!(false);
    out["annotations"] = json!({
        "readOnlyHint": all.iter().all(|a| a.effect == Effect::Reads),
        "destructiveHint": all.iter().any(|a| a.effect == Effect::Changes),
        "openWorldHint": false,
    });
    out
}
fn properties<C: 'static>(all: &[&'static Action<C>]) -> Map<String, Value> {
    let names: Vec<&str> = all.iter().map(|a| short(a)).collect();
    let mut out = Map::from_iter([("do".to_string(), json!({"type": "string", "enum": names}))]);
    let all: Vec<(&Action<C>, &Arg)> = all.iter().flat_map(|a| a.all_args().map(move |arg| (*a, arg))).collect();
    for (_, arg) in &all {
        if out.contains_key(arg.name) {
            continue;
        }
        let same: Vec<&(&Action<C>, &Arg)> = all.iter().filter(|(_, other)| other.name == arg.name).collect();
        let mut texts: Vec<(&str, Vec<&str>)> = vec![];
        for (action, other) in &same {
            match texts.iter_mut().find(|t| t.0 == other.help) {
                Some(t) => t.1.push(short(action)),
                None => texts.push((other.help, vec![short(action)])),
            }
        }
        let text = match &texts[..] {
            [(text, _)] => text.to_string(),
            _ => texts.iter().map(|(t, of)| format!("{}: {t}", of.join(", "))).collect::<Vec<_>>().join(". "),
        };
        let kinds: Vec<Kind> = same.iter().map(|(_, a)| a.kind).collect();
        let mut one = schema(&kinds);
        one["description"] = json!(text);
        out.insert(arg.name.into(), one);
    }
    out
}
fn schema(kinds: &[Kind]) -> Value {
    if kinds.iter().any(|k| matches!(k, Kind::Addresses | Kind::Texts)) {
        return json!({"type": ["string", "array"], "items": {"type": "string"}});
    }
    let is_text = |k: &Kind| matches!(k, Kind::Address | Kind::Text);
    match kinds[0] {
        first if is_text(&first) && kinds.iter().all(is_text) => json!({"type": "string"}),
        first if kinds.iter().any(|k| *k != first) => json!({}),
        Kind::Number => json!({"type": "number"}),
        Kind::YesNo => json!({"type": "boolean"}),
        Kind::Vector => json!({"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3}),
        Kind::Pairs => json!({"type": "object"}),
        Kind::Choice(all) => json!({"type": "string", "enum": all}),
        _ => json!({}),
    }
}
fn scene() -> Value {
    let mut out = group("scene");
    let text = |t: &str| json!({"type": "string", "description": t});
    let old = [
        ("scene", text("The scene, default is the start scene")),
        (
            "thing",
            text(
                "In scenes of the old form with [[entity]]: a name, file.toml:line, tag:x, model:x, kind:light, \
                 group:x, file:x, prefab:x, *, env, camera, top",
            ),
        ),
        ("key", text("For get and set: pos, light.power, path.0")),
        ("value", json!({"description": "For set. null removes the key"})),
        ("kind", text("For add: entity, place, prefab, scatter, light, water, mist, zone")),
        ("values", json!({"type": "object", "description": "For add: the table of the new thing"})),
        ("rows", text("For add place: one row per line, x y z yaw pitch roll scale")),
        ("file", text("For add and move: file in the folder of the scene, created if missing")),
        ("after", text("For add and move: behind this thing")),
        ("group", text("For move: folder in the scene tree")),
        ("max", json!({"type": "integer", "description": "For split: longest file in lines"})),
        ("limit", json!({"type": "integer", "description": "For list"})),
    ];
    for (name, schema) in old {
        out["inputSchema"]["properties"][name] = schema;
    }
    out["inputSchema"]["properties"]["name"]["description"] =
        json!("The scene, for new and prefab the name of the new file");
    out["inputSchema"]["properties"]["do"]["enum"] = json!(SCENE);
    let about = "\nScenes of the old form with [[entity]] are also changed here, thing by thing. Everything made of \
                 [[object]] is changed with the tools object, component and prefab.";
    out["description"] = json!(out["description"].as_str().unwrap_or_default().to_string() + about);
    out
}
fn land() -> Value {
    let mut out = group("land");
    let other = super::tools::land();
    let about = [&out, &other].map(|t| t["description"].as_str().unwrap_or_default().to_string()).join("\n");
    out["description"] = json!(about);
    let (all, new) = (&other["inputSchema"]["properties"], &mut out["inputSchema"]["properties"]);
    for (name, schema) in all.as_object().into_iter().flatten() {
        let own = std::mem::replace(&mut new[name], schema.clone());
        match (name.as_str(), own.is_null()) {
            (_, true) => {}
            ("do", _) => {
                let both = [&own, schema].map(|s| s["enum"].as_array().cloned().unwrap_or_default());
                new[name]["enum"] = json!(both.concat());
            }
            _ => {
                let texts = [&own, schema].map(|s| s["description"].as_str().unwrap_or_default().to_string());
                new[name] = json!({ "description": format!("For add: {}. {}", texts[0], texts[1]) });
            }
        }
    }
    out
}
pub fn take(root: &Workspace, game: &str, mut args: Map<String, Value>) -> Result<Value> {
    let all = tools::assets::ALL;
    let names = || all.iter().map(short).collect::<Vec<_>>().join(", ");
    let word = args.remove("do").with_context(|| format!("'do' is missing: {}", names()))?;
    let action = find(all, &format!("assets.{}", word.as_str().unwrap_or_default()))?;
    let args = words::softened(action, args);
    if let Some(answer) = gate::held_as(root, game, &action.name.replace('.', " "), spelled(root, game, action, &args))?
    {
        return Ok(answer);
    }
    tools::assets::call(root, game, action.name, &args)
}
fn spelled<C>(root: &Workspace, game: &str, action: &Action<C>, args: &Args) -> Vec<String> {
    let mut out = vec!["--game".into(), root.game(game).display().to_string()];
    out.extend(action.name.split('.').map(String::from));
    for arg in action.all_args() {
        let Some(value) = args.get(arg.name).filter(|v| **v != json!(false)) else { continue };
        out.extend(arg.flag.then(|| format!("--{}", arg.name)));
        match value {
            Value::Bool(_) => {}
            Value::Array(all) => out.extend(all.iter().map(spoken)),
            one => out.push(spoken(one)),
        }
    }
    out
}
fn spoken(value: &Value) -> String {
    value.as_str().map_or_else(|| value.to_string(), String::from)
}
pub fn call(root: &Workspace, game: &str, group: &str, mut args: Map<String, Value>) -> Result<Value> {
    let names = || in_group(group).map(short).collect::<Vec<_>>().join(", ");
    let word = args.get("do").and_then(Value::as_str).with_context(|| format!("'do' is missing: {}", names()))?;
    let name = format!("{group}.{word}");
    if group == "scene" && !in_group(group).any(|a| a.name == name && args.contains_key("name")) {
        gate::refuse(root, game, &format!("scene {word}"))?;
        return tools::scene::call(root, game, args);
    }
    if group == "land" && !in_group(group).any(|a| a.name == name) {
        gate::refuse(root, game, &format!("land {word}"))?;
        return tools::land::call(root, game, args);
    }
    args.remove("do");
    let args = match in_group(group).find(|a| a.name == name) {
        Some(action) => words::softened(action, args),
        None => Args(args),
    };
    acts::call(root, game, &name, args)
}
#[cfg(test)]
pub fn old_editor() -> Value {
    let old = ["editor.state", "editor.select", "editor.show", "editor.open"];
    let about = "What the human sees in the open editor: what they have selected and did last, how your changes are \
                 treated, and showing them something. Needs the open editor.";
    described("editor", about, &in_group("editor").filter(|a| old.contains(&a.name)).collect::<Vec<_>>())
}
