use super::{seat::Seat, tools::tool};
use crate::{
    acts::{goes, voice},
    cli::tree::{Leaf, leaves},
    client::WAITS,
};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Map, Value, json};
use skald_edit::actions::{Who, meant};
use std::{
    process::{Command, Stdio},
    sync::LazyLock,
};

const LONGEST: usize = 72;
const OPEN: &str = "open";

pub struct Topic {
    pub name: &'static str,
    about: &'static str,
    of: &'static [&'static str],
}
pub const TOPICS: &[Topic] = &[
    Topic {
        name: "project",
        about: "The game as a whole: begin one, packages, translation, the finished build.",
        of: &["new", "package", "text", "build", "pack", "upgrade", "types", "example", "doctor"],
    },
    Topic {
        name: "stock",
        about: "Models, surfaces, effects, sounds and music made from rules without a download, and your own files.",
        of: &["model", "material", "effect", "sound", "import", "video", "motions", "voice", "lips", "recipe"],
    },
    Topic {
        name: "measure",
        about: "Pictures, films and numbers: is it calm, fair, fast to drive, does it hold? For a single look use 'look'.",
        of: &["shot", "film", "compare", "calm", "upscale", "listen", "balance", "car", "track", "break", "sim", "net"],
    },
];

pub const OTHERS: &[(&str, &str)] = &[
    ("play", "opens a window and stays until a player closes it. 'editor play' and 'press' play for an agent"),
    ("dev", "stays until somebody ends it. The tools start it themselves when they need it"),
    ("edit", "opens the window of the human"),
    ("mcp", "is this server"),
    ("blender", "changes another program of the human"),
    ("vscode", "changes another program of the human"),
    ("host", "stays until somebody ends it, and lets others in"),
    ("directory", "stays until somebody ends it, and lets others in"),
    ("net relay", "stays until somebody ends it, and lets others in"),
    ("merge-file", "is called by git"),
];

const TOOLS: &[&str] =
    &["check", "test", "playtest", "docs", "assets", "land", "scene", "sim run", "sim balance", "sim bench"];

const NOTES: &[(&str, &str)] = &[
    ("new", "internet"),
    ("net find", "internet"),
    ("package add", "internet, asks the human"),
    ("package check", "internet"),
    ("package clean", "deletes, asks the human"),
    ("package fetch", "internet, asks the human"),
    ("package own", "asks the human"),
    ("package remove", "deletes, asks the human"),
    ("package search", "internet"),
    ("package show", "internet"),
    ("package update", "internet, asks the human"),
    ("upgrade", "internet"),
    ("build", "asks the human"),
];

static ALL: LazyLock<Vec<Leaf>> = LazyLock::new(leaves);

fn is_in(all: &[&str], name: &str) -> bool {
    let first = name.split(' ').next().unwrap_or_default();
    all.contains(&name) || all.contains(&first)
}
pub fn has_a_tool(name: &str) -> bool {
    is_in(TOOLS, name)
}
pub fn reason(name: &str) -> Option<&'static str> {
    OTHERS.iter().find(|o| o.0 == name).map(|o| o.1)
}
pub fn of(topic: &Topic) -> impl Iterator<Item = &'static Leaf> {
    let all = topic.of;
    ALL.iter().filter(move |l| is_in(all, &l.name) && !has_a_tool(&l.name) && reason(&l.name).is_none())
}
fn first(about: &str) -> String {
    let end = [". ", ": ", " (", ", or "].iter().filter_map(|stop| about.find(stop)).min().unwrap_or(about.len());
    let text = about[..end].trim_end_matches('.');
    if text.chars().count() <= LONGEST {
        return text.into();
    }
    let short: String = text.chars().take(LONGEST).collect();
    format!("{} …", short.rsplit_once(' ').map_or(short.as_str(), |s| s.0))
}
fn marks(name: &str) -> String {
    let own = NOTES.iter().find(|n| n.0 == name).map(|n| n.1).unwrap_or_default();
    let waits = if goes::may_write(name) && !own.contains("asks") { "writes" } else { "" };
    let all: Vec<&str> = [own, waits].into_iter().filter(|t| !t.is_empty()).collect();
    if all.is_empty() { String::new() } else { format!(" [{}]", all.join(", ")) }
}
pub fn list() -> Vec<Value> {
    TOPICS.iter().map(described).collect()
}
fn described(topic: &Topic) -> Value {
    let mut names: Vec<&str> = of(topic).map(|l| l.name.as_str()).collect();
    let mut lines: Vec<String> =
        of(topic).map(|l| format!("{}: {}{}", l.name, first(&l.about), marks(&l.name))).collect();
    if topic.name == "project" {
        names.push(OPEN);
        lines.push(format!("{OPEN}: Go on with another game, args is its folder or name"));
    }
    let about = format!(
        "{} help=true shows the arguments of a command. [writes] waits for the human where they want to be asked \
         first.\n{}",
        topic.about,
        lines.join("\n")
    );
    let mut out = tool(
        topic.name,
        &about,
        json!({
            "command": {"type": "string", "enum": names},
            "args": {
                "type": "array", "items": {"type": "string"},
                "description": "Words as on the command line: [\"box\", \"--like\", \"crate\"]",
            },
            "help": {"type": "boolean"},
        }),
    );
    out["inputSchema"]["required"] = json!(["command"]);
    out["inputSchema"]["additionalProperties"] = json!(false);
    let internet = of(topic).any(|l| marks(&l.name).contains("internet"));
    out["annotations"] = json!({"readOnlyHint": false, "destructiveHint": true, "openWorldHint": internet});
    out
}
pub fn call(seat: &mut Seat, topic: &Topic, args: &Map<String, Value>) -> Result<Value> {
    let names = || of(topic).map(|l| l.name.as_str()).collect::<Vec<_>>();
    let name = args.get("command").and_then(Value::as_str);
    let name = name.with_context(|| format!("'command' is missing: {}", names().join(", ")))?;
    let words = words(args.get("args"))?;
    if topic.name == "project" && name == OPEN {
        let [to] = &words[..] else { bail!("say which game in args, as its folder or its name: [\"mygame\"]") };
        return Ok(json!({"game": seat.open(to)?}));
    }
    let Some(leaf) = of(topic).find(|l| l.name == name) else {
        let near = meant(name, names().into_iter()).map(|n| format!(", did you mean '{n}'?")).unwrap_or(".".into());
        bail!("'{}' has no command '{name}'{near} It has: {}", topic.name, names().join(", "));
    };
    if args.get("help") == Some(&json!(true)) || words.iter().any(|w| w == "--help" || w == "-h") {
        return Ok(json!(leaf.help()));
    }
    ensure!(!words.iter().any(|w| w == "--game" || w == "--as"), "--game and --as are not needed here, leave them out");
    let mut said = run(seat, name, &words)?;
    if name == "new" && !words.iter().any(|w| w == "--list") {
        let made = made(&words).context("say how the new game is called")?;
        said = json!({"game": seat.open(made)?, "said": said, "next": "every tool works on this game from now on"});
    }
    Ok(said)
}
fn made(words: &[String]) -> Option<&str> {
    let (mut name, mut example, mut all) = (None, None, words.iter().map(String::as_str));
    while let Some(word) = all.next() {
        match word {
            "--example" => example = all.next(),
            "--kind" => drop(all.next()),
            _ if word.starts_with("--example=") => example = word.split_once('=').map(|w| w.1),
            _ if word.starts_with('-') => {}
            _ => name = name.or(Some(word)),
        }
    }
    name.or_else(|| example?.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next())
}
fn words(args: Option<&Value>) -> Result<Vec<String>> {
    let one = |v: &Value| match v {
        Value::String(text) => Ok(text.clone()),
        Value::Number(n) => Ok(n.to_string()),
        other => bail!("args is a list of words, and {other} is none"),
    };
    match args {
        None | Some(Value::Null) => Ok(vec![]),
        Some(Value::Array(all)) => all.iter().map(one).collect(),
        Some(Value::String(text)) => Ok(text.split_whitespace().map(String::from).collect()),
        Some(other) => one(other).map(|w| vec![w]),
    }
}
fn run(seat: &Seat, name: &str, words: &[String]) -> Result<Value> {
    let mut c = Command::new(std::env::current_exe()?);
    c.current_dir(&seat.at).stdin(Stdio::null());
    if let Some(dir) = seat.dir().filter(|_| name != "new") {
        c.arg("--game").arg(dir);
    }
    let by = voice::author();
    if by.kind == Who::Agent {
        c.env("SKALD_AGENT", by.name);
    }
    let out = c.args(name.split(' ')).args(words).output()?;
    let [said, wrong] = [&out.stdout, &out.stderr].map(|b| String::from_utf8_lossy(b).trim().to_string());
    if !out.status.success() && out.status.code() != Some(WAITS) {
        bail!("{}", [said, wrong].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n"));
    }
    Ok(serde_json::from_str(&said).unwrap_or(if said.is_empty() { json!(wrong) } else { json!(said) }))
}

#[test]
fn the_new_game_is_found_whatever_stands_before_its_name() {
    let of = |line: &str| made(&line.split(' ').map(String::from).collect::<Vec<_>>()).map(String::from);
    for line in ["mill", "mill --kind empty", "--kind empty mill", "--kind=empty mill", "--example puzzle mill"] {
        assert_eq!(of(line).as_deref(), Some("mill"), "{line}");
    }
    for line in ["--example puzzle", "--example=puzzle", "--untested --example ../examples/puzzle/"] {
        assert_eq!(of(line).as_deref(), Some("puzzle"), "{line}");
    }
    assert_eq!(of("--kind empty"), None);
}
#[test]
fn a_description_is_one_short_line() {
    assert_eq!(first("Build the finished game into dist/"), "Build the finished game into dist/");
    assert_eq!(first("Bring a model (.glb, .gltf) into a game"), "Bring a model");
    assert_eq!(first("Render a film without a window: every frame"), "Render a film without a window");
    assert!(first(&"many words ".repeat(20)).chars().count() < LONGEST + 3);
    assert_eq!((marks("model new"), marks("model list")), (" [writes]".into(), String::new()));
}
