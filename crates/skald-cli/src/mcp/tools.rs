//! Die Werkzeuge, die ein Agent sieht: alle Live-Befehle, dazu `check`, `test`, `docs` und `recipe`.
use super::picture::jpeg;
use crate::{
    client::pretty,
    commands::{Arg, COMMANDS, Command, Kind},
    dev, tools,
};
use serde_json::{Map, Value, json};
use skald_core::{assets::Folder, files::Workspace};
use std::path::Path;

pub fn list() -> Vec<Value> {
    let mut v: Vec<Value> = COMMANDS.iter().map(live).collect();
    v.push(tool(
        "check",
        "Check all files of the game without a graphics card: scenes, scripts, materials, animations, cutscenes.",
        json!({"all": {"type": "boolean", "description": "Name every missing model and texture set, not only five"}}),
    ));
    v.push(tool(
        "test",
        "Let the bots in bots/ play the game without a picture.",
        json!({"bot": {"type": "string", "description": "Only this bot"}}),
    ));
    v.push(tool(
        "playtest",
        "Let made-up players of five styles play the game and report crashes, holes, dead ends, unreachable goals and \
         hits from outside the picture, each with a replay and a picture. Takes minutes for a long game.",
        json!({
            "runs": {"type": "integer", "description": "Default 10"},
            "time": {"type": "number", "description": "Longest run in seconds of game time, default 600"},
            "seed": {"type": "integer", "description": "The same seed gives the same runs, default 1"},
            "scene": {"type": "string", "description": "Default: the start scene"},
            "styles": {"type": "string", "description": "careful, rushing, exploring, clumsy, lost. Default: all in turn"},
            "vary": {"type": "string", "description": "NAME=VALUES from [vary] in playtest.toml, e.g. boss.hp=0.8,1,1.2"},
        }),
    ));
    v.push(scene());
    v.push(land());
    v.push(simulate());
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
/// `skald scene`, alle Unterbefehle in einem Werkzeug
fn scene() -> Value {
    let text = |t: &str| json!({"type": "string", "description": t});
    let all = ["list", "get", "set", "add", "move", "delete", "copy", "prefab", "unpack", "split", "format"];
    let mut t = tool(
        "scene",
        "Edit the text files of a scene thing by thing and keep comments, order and formatting. list without a thing \
         shows the files. get and set work with keys like pos or light.power. A running dev mode reloads the result.",
        json!({
            "do": {"type": "string", "enum": all},
            "scene": text("Default: the start scene"),
            "thing": text("Name, file.toml:line, tag:x, model:x, kind:light, group:x, file:x, prefab:x, *, or several \
                           with commas. Also: env, camera, top"),
            "key": text("For get and set: pos, light.power, path.0"),
            "value": {"description": "For set. null removes the key"},
            "kind": text("For add: entity, place, prefab, scatter, light, water, mist, zone"),
            "values": {"type": "object", "description": "For add: the table of the new thing"},
            "rows": text("For add place: one row per line, x y z yaw pitch roll scale"),
            "file": text("For add and move: file in the folder of the scene, created if missing"),
            "after": text("For add and move: behind this thing"),
            "group": text("For move: folder in the scene tree"),
            "name": text("For prefab: name of the new file in prefabs/"),
            "max": {"type": "integer", "description": "For split: longest file in lines"},
            "limit": {"type": "integer", "description": "For list"},
            "dry": {"type": "boolean", "description": "Only say what would change"},
        }),
    );
    t["inputSchema"]["required"] = json!(["do"]);
    t
}
/// `skald land`, ebenso
fn land() -> Value {
    let text = |t: &str| json!({"type": "string", "description": t});
    let number = |t: &str| json!({"type": "number", "description": t});
    let mut t = tool(
        "land",
        "Landscapes in lands/. describe: heights, rivers, roads and what looks wrong. map: picture with contour lines. \
         at: everything about one place. section: a cut. flat: where a village fits. sketch: a new land file from a \
         sentence such as 'river from the north, village on the plateau'.",
        json!({
            "do": {"type": "string", "enum": ["describe", "map", "at", "section", "flat", "sketch"]},
            "land": text("Name of the file in lands/, default is that of the start scene"),
            "at": text("For map: middle as x,z"),
            "size": number("For map and sketch: edge in metres"),
            "show": {"type": "string", "enum": ["map", "slope", "moist", "light", "ground", "plants"]},
            "pixels": {"type": "integer", "description": "For map"},
            "x": number("For at"),
            "z": number("For at"),
            "from": text("For section: x,z"),
            "to": text("For section: x,z"),
            "width": number("For flat, in metres"),
            "depth": number("For flat, in metres"),
            "limit": {"type": "integer", "description": "For flat"},
            "sentence": text("For sketch"),
            "seed": {"type": "integer", "description": "For sketch"},
            "replace": {"type": "boolean", "description": "For sketch: replace a land of this name"},
            "scene": {"type": "boolean", "description": "For sketch: also write a scene to walk in, and its script"},
        }),
    );
    t["inputSchema"]["required"] = json!(["do"]);
    t
}
/// `skald sim run`, `balance` und `bench`, ohne laufendes Spiel
fn simulate() -> Value {
    let text = |t: &str| json!({"type": "string", "description": t});
    let texts = |t: &str| json!({"type": "array", "items": {"type": "string"}, "description": t});
    let number = |t: &str| json!({"type": "number", "description": t});
    tool(
        "simulate",
        "Let a simulation from sims/ run without graphics. run: its numbers over time. balance: every combination of \
         values, when each tips over and what went first. bench: time per step.",
        json!({
            "do": {"type": "string", "enum": ["run", "balance", "bench"]},
            "name": text("File in sims/. Default: the one of the start scene"),
            "years": number("How long"),
            "days": number("How long"),
            "set": texts("Values for this run: param.rain=0.2"),
            "seed": {"type": "integer"},
            "show": texts("Numbers to print: people, price.*"),
            "rows": {"type": "integer", "description": "For run: rows of the table"},
            "books": {"type": "boolean", "description": "For run: check that money and goods balance"},
            "from": text("For run: go on from this file, which skald sim run --save wrote"),
            "try": texts("For balance: param.rain=0.1,0.2,0.4"),
            "seeds": {"type": "integer", "description": "For balance: runs per combination"},
            "goal": text("For balance: people > 500"),
            "people": {"type": "integer", "description": "For bench: people at the start"},
        }),
    )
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
pub fn call(root: &Workspace, game: &str, name: &str, args: Map<String, Value>) -> Value {
    let text = |k: &str| args.get(k).and_then(|t| t.as_str());
    let r = match name {
        "docs" => {
            let pages = Folder::open(root, game).map(|f| f.packs.pages()).unwrap_or_default();
            tools::docs(text("topic"), &pages).map(Value::String)
        }
        "recipe" => tools::recipe::recipe(&root.home, text("topic")).map(Value::String),
        "check" => tools::check(root, game, args.get("all") == Some(&json!(true))).and_then(|mut e| {
            if e.is_empty() {
                e.push("Everything is fine".into());
            }
            e.extend(tools::hints(root, game)?);
            Ok(json!(e.join("\n")))
        }),
        "test" => tools::test(root, game, tools::TestOpts { bot: text("bot"), jobs: None }, |_| ())
            .map(|r| json!(r.iter().map(|x| x.line()).collect::<Vec<_>>().join("\n"))),
        "playtest" => tools::playtest::Opts::from_json(&args).and_then(|o| tools::playtest::playtest(root, game, &o)),
        "scene" => tools::scene::call(root, game, args),
        "land" => tools::land::call(root, game, args),
        "simulate" => tools::sim::call(root, game, args),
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
