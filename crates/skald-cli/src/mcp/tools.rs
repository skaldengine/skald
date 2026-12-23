//! Die Werkzeuge, die ein Agent sieht: alle Live-Befehle, dazu `check`, `test`, `docs` und `recipe`.
use super::picture::jpeg;
use crate::{
    client::pretty,
    commands::{Arg, COMMANDS, Command, Kind},
    dev, tools,
};
use serde_json::{Map, Value, json};
use std::path::Path;

pub fn list() -> Vec<Value> {
    let mut v: Vec<Value> = COMMANDS.iter().map(live).collect();
    v.push(tool(
        "check",
        "Check all files of the game without a graphics card: scenes, scripts, materials, animations, cutscenes.",
        json!({}),
    ));
    v.push(tool(
        "test",
        "Let the bots in bots/ play the game without a picture.",
        json!({"bot": {"type": "string", "description": "Only this bot"}}),
    ));
    let pages = tools::DOCS.iter().map(|d| d.0).collect::<Vec<_>>().join(", ");
    let topic = format!("{pages}, commands. Any other text is searched for");
    v.push(tool(
        "docs",
        "Read the reference. Without a topic: getting-started.",
        json!({"topic": {"type": "string", "description": topic}}),
    ));
    v.push(tool(
        "recipe",
        "Running examples of engine features: files, keys, calls, picture and cost. Without a topic: list them.",
        json!({"topic": {"type": "string", "description": "Name of an example, or a key or function it uses"}}),
    ));
    v
}
fn tool(name: &str, help: &str, args: Value) -> Value {
    json!({"name": name, "description": help, "inputSchema": {"type": "object", "properties": args}})
}
/// Ein Live-Befehl. Anders als bei den übrigen Werkzeugen stehen Pflichtangaben und das Verbot unbekannter dabei.
fn live(c: &Command) -> Value {
    let args: Map<String, Value> = c.args().map(|a| (a.name.to_string(), schema(a))).collect();
    let mut t = tool(c.name, c.help, args.into());
    t["inputSchema"]["required"] = c.args().filter(|a| a.need).map(|a| a.name).collect();
    t["inputSchema"]["additionalProperties"] = json!(false);
    t
}
fn schema(a: &Arg) -> Value {
    let mut t = match a.kind {
        Kind::Num => json!({"type": "number"}),
        Kind::Bool => json!({"type": "boolean"}),
        Kind::Vec3 => json!({"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3}),
        Kind::List => json!({"type": "array", "items": {"type": "string"}}),
        Kind::Text => json!({"type": "string"}),
    };
    t["description"] = json!(a.help);
    t
}

/// Ein Werkzeug ausführen. Auch ein Fehler ist für MCP eine Antwort.
pub fn call(root: &Path, game: &str, name: &str, args: Map<String, Value>) -> Value {
    let text = |k: &str| args.get(k).and_then(|t| t.as_str());
    let r = match name {
        "docs" => tools::docs(text("topic")).map(Value::String),
        "recipe" => tools::recipe::recipe(root, text("topic")).map(Value::String),
        "check" => tools::check(root, game)
            .map(|e| if e.is_empty() { json!("Everything is fine") } else { json!(e.join("\n")) }),
        "test" => tools::test(root, game, text("bot"))
            .map(|r| json!(r.iter().map(|x| x.line()).collect::<Vec<_>>().join("\n"))),
        _ => dev::ensure(root, game).and_then(|_| dev::ask(root, name, args)),
    };
    match r {
        Ok(v) => json!({"content": content(&v)}),
        Err(e) => json!({"content": [{"type": "text", "text": format!("{e:#}")}], "isError": true}),
    }
}
/// Text der Antwort und ihr erstes Bild
fn content(v: &Value) -> Vec<Value> {
    let mut c = vec![json!({"type": "text", "text": v.as_str().map_or_else(|| pretty(v), String::from)})];
    let first = v["images"].as_array().into_iter().flatten().find_map(|p| p.as_str());
    if let Some(Ok(d)) = first.map(|p| jpeg(Path::new(p))) {
        c.push(json!({"type": "image", "data": d, "mimeType": "image/jpeg"}));
    }
    c
}
