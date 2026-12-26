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
        Arg::flag("like", Kind::Text, "What it starts as: empty, or a screen of the game that is copied"),
    ],
    effect: Effect::Changes,
    run: Some(new),
};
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
    let text = match args.text("like").unwrap_or("empty") {
        "empty" => EMPTY.replace("NAME", last),
        other => {
            let file = p.open_screen(other)?;
            p.text(&file).with_context(|| format!("{file} is not open"))?
        }
    };
    let file = format!("screens/{name}.toml");
    read(&file, &text).map_err(|e| anyhow::anyhow!("{e}"))?;
    p.transact(&format!("New screen {name}"), |p| {
        p.create(&file)?;
        p.set_text(&file, &text)
    })?;
    Ok(Answer::with("file", json!(file)))
}
