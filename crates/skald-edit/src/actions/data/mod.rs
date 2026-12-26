use super::{
    Action, Answer, Arg, Args,
    Effect::{Changes, Reads},
    Kind,
    object::pairs,
};
use crate::{
    Project, Value,
    begin::{self, KINDS},
};
use anyhow::{Result, bail, ensure};
use serde_json::json;

const FILE: Arg =
    Arg::must("file", Kind::Text, "File of the game, for example game.toml, input.toml or scenes/mill.toml");
const KEY: &str = "For example title, build.icon or action.jump.keys. One of several is meant by its name or number";

pub(super) const GET: Action = Action {
    name: "data.get",
    help: "Read a file of the game, or one value of it",
    args: &[FILE, Arg::may("key", Kind::Text, KEY)],
    effect: Reads,
    run: Some(get),
};
pub(super) const SET: Action = Action {
    name: "data.set",
    help: "Change values in a file: project settings, keys, sounds, quests, the light of a scene, everything but objects",
    args: &[
        FILE,
        Arg::may("key", Kind::Text, KEY),
        Arg::may("value", Kind::Any, "The new value"),
        Arg::may("with", Kind::Pairs, "Several at once: camera.fov=40 camera.focus=3"),
    ],
    effect: Changes,
    run: Some(set),
};
pub(super) const UNSET: Action = Action {
    name: "data.unset",
    help: "Take a value, a table or one of a list out of a file",
    args: &[FILE, Arg::must("key", Kind::Text, KEY)],
    effect: Changes,
    run: Some(unset),
};
pub(super) const ADD: Action = Action {
    name: "data.add",
    help: "Add a table to a file: a zone, water, mist or joint to a scene, a step to a quest, a tile to a tile set",
    args: &[
        FILE,
        Arg::must("key", Kind::Text, "Its name in the file, for example mist, clip.run or step"),
        Arg::may("with", Kind::Pairs, "Its values"),
        Arg::flag("list", Kind::YesNo, "One of several, [[step]]. Known by itself where there already is one"),
    ],
    effect: Changes,
    run: Some(add),
};
pub(super) const WRITE: Action = Action {
    name: "data.write",
    help: "Write the whole text of a file, for example of a script. It is made if it is missing",
    args: &[FILE, Arg::must("text", Kind::Text, "Everything that stands in it from now on")],
    effect: Changes,
    run: Some(write),
};
pub(super) const NEW: Action = Action {
    name: "data.new",
    help: "Begin something new with a file or an entry that already works",
    args: &[
        Arg::must("kind", Kind::Choice(KINDS), "What it is"),
        Arg::must("name", Kind::Text, "Its name. An option has a page in front: game.difficulty"),
        Arg::flag("like", Kind::Text, "For a shader: surface, decal, water, particles, picture or light"),
        Arg::flag("scene", Kind::Text, "For a bot: the scene it plays, default is the open one or the start scene"),
    ],
    effect: Changes,
    run: Some(new),
};

fn text<'a>(args: &'a Args, name: &str) -> &'a str {
    args.text(name).unwrap_or_default()
}
fn file(args: &Args) -> String {
    text(args, "file").trim().replace('\\', "/")
}
fn get(p: &mut Project, args: &Args) -> Result<Answer> {
    Ok(Answer::with("value", p.data(&file(args), text(args, "key"))?))
}
fn set(p: &mut Project, args: &Args) -> Result<Answer> {
    let (file, key, more) = (file(args), text(args, "key"), pairs(args));
    let mut all: Vec<(String, Value)> = vec![];
    match (args.get("value"), key) {
        (Some(_), "") => bail!("say which key gets this value"),
        (Some(value), key) => all.push((key.into(), value.clone())),
        (None, key) if more.is_empty() => {
            bail!("{key} needs a value, for example: skald data set {file} title \"Mill\"")
        }
        _ => {}
    }
    let front = if key.is_empty() || !all.is_empty() { String::new() } else { format!("{key}.") };
    all.extend(more.into_iter().map(|(k, v)| (format!("{front}{k}"), v)));
    let label = if let [one] = &all[..] { format!("Set {} in {file}", one.0) } else { format!("Change {file}") };
    p.transact(&label, |p| all.into_iter().try_for_each(|(key, value)| p.set_data(&file, &key, value)))?;
    Ok(Answer::default())
}
fn unset(p: &mut Project, args: &Args) -> Result<Answer> {
    let (file, key) = (file(args), text(args, "key"));
    p.transact(&format!("Take {key} out of {file}"), |p| p.unset_data(&file, key))?;
    Ok(Answer::default())
}
fn add(p: &mut Project, args: &Args) -> Result<Answer> {
    let (file, key) = (file(args), text(args, "key"));
    let is_marked = key.starts_with("[[");
    let key = key.trim_matches(['[', ']']);
    ensure!(!key.is_empty(), "'key' is the name of the table, for example mist or clip.run");
    let list = is_marked || args.yes("list");
    p.transact(&format!("Add {key} to {file}"), |p| p.add_data(&file, key, list, pairs(args).into()))?;
    Ok(Answer::default())
}
fn write(p: &mut Project, args: &Args) -> Result<Answer> {
    let file = file(args);
    p.transact(&format!("Write {file}"), |p| p.write_data(&file, text(args, "text")))?;
    Ok(Answer::default())
}
fn new(p: &mut Project, args: &Args) -> Result<Answer> {
    let wish = begin::Wish { like: args.text("like"), scene: args.text("scene") };
    let made = begin::begin(p, text(args, "kind"), text(args, "name"), &wish)?;
    let mut answer = Answer::with("file", json!(made.file));
    answer.more.insert("name".into(), json!(made.name));
    Ok(answer)
}
