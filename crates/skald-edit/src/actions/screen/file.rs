use crate::{
    Project,
    actions::{Action, Answer, Arg, Args, Effect, Kind},
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use skald_screen::read;

pub(in crate::actions) const LIST: Action = Action {
    name: "screen.list",
    help: "List the menus and displays in screens/",
    args: &[],
    effect: Effect::Reads,
    run: Some(list),
};
pub(in crate::actions) const NEW: Action = Action {
    name: "screen.new",
    help: "Make a menu or a display in screens/, empty or as a copy of a ready one",
    args: &[
        Arg::must("name", Kind::Text, "The file in screens/, for example pause or shop/stall"),
        Arg::flag(
            "like",
            Kind::Text,
            "What it starts as: empty, menu, pause, health, dialogue or a screen of the game",
        ),
    ],
    effect: Effect::Changes,
    run: Some(new),
};
pub(in crate::actions) const SCRIPT: Action = Action {
    name: "screen.script",
    help: "Write the lines of a script that open a screen, with its values and functions",
    args: &[Arg::must("name", Kind::Text, "The file in screens/")],
    effect: Effect::Reads,
    run: Some(script),
};
pub const READY: &[(&str, &str, &str)] = &[
    ("empty", "A panel with a title", EMPTY),
    ("menu", "The first menu of a game: continue, new game, settings, quit", include_str!("ready/menu.toml")),
    ("pause", "A menu over the game that waits", include_str!("ready/pause.toml")),
    ("health", "A bar for the health and a number of coins at the upper edge", include_str!("ready/health.toml")),
    ("dialogue", "Who speaks, what they say, and answers to choose from", include_str!("ready/dialogue.toml")),
];
const EMPTY: &str = "[screen]\nmodal = true\n\n[[block]]\nname = \"NAME\"\nkind = \"panel\"\nw = 460\npad = 30\n\
                     gap = 14\n\n[[block]]\nname = \"NAME/title\"\nkind = \"text\"\ntext = \"Title\"\n\
                     style = \"heading\"\n";

fn list(p: &mut Project, _: &Args) -> Result<Answer> {
    let mut out: Vec<Value> = vec![];
    for file in p.screens() {
        let name = &file["screens/".len()..file.len() - ".toml".len()];
        let read = p.open(&file).and_then(|_| p.screen(&file));
        out.push(match read {
            Ok(s) => {
                let modal = s.head.get("modal").and_then(|v| v.as_bool()).unwrap_or(false);
                let what = if modal { "menu" } else { "display" };
                json!({ "name": name, "file": file, "kind": what, "blocks": s.blocks.len() })
            }
            Err(e) => json!({ "name": name, "file": file, "error": format!("{e:#}") }),
        });
    }
    Ok(Answer::with("screens", out.into()))
}
fn new(p: &mut Project, args: &Args) -> Result<Answer> {
    let given = args.text("name").unwrap_or_default().trim();
    let name = given.strip_prefix("screens/").unwrap_or(given);
    let name = name.strip_suffix(".toml").unwrap_or(name);
    let good = |part: &str| !part.is_empty() && part.chars().all(|c| c.is_alphanumeric() || "_-".contains(c));
    ensure!(name.split('/').all(good), "'{name}' is no name for a screen, take letters, digits, _ and -");
    let last = name.rsplit('/').next().unwrap_or(name);
    let like = args.text("like").unwrap_or("empty");
    let ready = READY.iter().find(|r| r.0 == like).filter(|_| p.open_screen(like).is_err());
    let text = if let Some(ready) = ready {
        ready.2.replace("NAME", last)
    } else {
        let own = p.open_screen(like).with_context(|| {
            let names: Vec<&str> = READY.iter().map(|r| r.0).collect();
            format!("--like takes {} or a screen of the game", names.join(", "))
        })?;
        p.text(&own).with_context(|| format!("{own} is not open"))?
    };
    let file = format!("screens/{name}.toml");
    read(&file, &text).map_err(|e| anyhow::anyhow!("{e}"))?;
    p.transact(&format!("New screen {name}"), |p| {
        p.create(&file)?;
        p.set_text(&file, &text)
    })?;
    Ok(Answer::with("file", json!(file)))
}
fn script(p: &mut Project, args: &Args) -> Result<Answer> {
    let file = p.open_screen(args.text("name").unwrap_or_default())?;
    Ok(Answer::with("script", json!(p.screen(&file)?.script())))
}
