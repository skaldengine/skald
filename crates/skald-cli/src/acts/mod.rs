#[cfg(test)]
mod gaps;
pub mod gate;
pub mod goes;
pub mod help;
mod large;
mod line;
mod measure;
mod on;
pub mod permit;
#[cfg(test)]
mod real;
#[cfg(test)]
mod tests;
pub mod voice;
pub mod witness;
pub mod words;

pub use large::agents;
pub use line::run as from_line;
pub use on::{act, act_as, on_files, shortened, told};

use crate::dev;
use anyhow::{Result, anyhow, ensure};
use serde_json::{Value, json};
use skald_core::{assets::Folder, files::Workspace};
use skald_edit::{
    Project,
    actions::{self, ALL, Action, Args, Effect},
};
use skald_editor::actions::ways;
use std::sync::LazyLock;

pub const GROUPS: &[&str] = &[
    "object",
    "component",
    "prefab",
    "data",
    "edit",
    "scene",
    "screen",
    "file",
    "land",
    "moves",
    "cutscene",
    "git",
    "editor",
];
pub const NO_EDITOR: &str = "the editor is not open, so nobody sees anything there. Start it with: skald edit";

static SHOWN: LazyLock<Vec<Action>> = LazyLock::new(|| {
    let built = skald_editor::actions::ALL.iter().filter(|a| a.run.is_some());
    built.map(|a| Action { name: a.name, help: a.help, args: a.args, effect: a.effect, run: None }).collect()
});

pub fn all() -> impl Iterator<Item = &'static Action> {
    ALL.iter().chain(SHOWN.iter())
}
pub fn is_shown(name: &str) -> bool {
    SHOWN.iter().any(|a| a.name == name)
}
pub fn find(name: &str) -> Result<&'static Action> {
    all().find(|a| a.name == name).map_or_else(|| actions::find(ALL, name), Ok)
}
pub fn in_group(group: &str) -> impl Iterator<Item = &'static Action> {
    all().filter(move |a| a.group() == group)
}
pub fn is_command(name: &str) -> bool {
    all().any(|a| a.name == name)
}
pub fn checked(name: &str, args: &Args) -> Result<&'static Action> {
    let action = find(name)?;
    action.check(args).map_err(|e| anyhow!("{e}\nUsage: {}", help::usage(action)))?;
    Ok(action)
}
pub fn project(folder: &Folder) -> Project {
    let mut p = Project::new(&folder.game);
    p.trash = folder.root.join("cache/trash");
    p
}
pub fn call(root: &Workspace, game: &str, name: &str, args: Args) -> Result<Value> {
    let action = checked(name, &args)?;
    if name == "editor.commands" {
        return Ok(ways::table(args.text("find").unwrap_or_default()));
    }
    if dev::runs(root, game) {
        return dev::ask(root, name, args.0);
    }
    ensure!(!is_shown(name), NO_EDITOR);
    if action.group() == "edit" && action.effect == Effect::Runs {
        let why = "neither the editor nor the dev mode runs, so there is nobody who could bundle your changes";
        return Ok(json!({ "warnings": [why] }));
    }
    ensure!(
        name != "edit.proposal",
        "no editor is open, so nothing waits for anybody: without it changes of agents count at once"
    );
    ensure!(name != "edit.list", "no editor is open, and only it keeps a list of what happened. git diff says it too");
    ensure!(
        action.group() != "edit",
        "steps can only be taken back while the editor or the dev mode runs, since nobody else remembers them. Start \
         it before you change something: skald dev --headless. What was changed without it: git diff, git restore"
    );
    ensure!(
        name != "object.keep" || args.get("with").is_some(),
        "no game is running whose values could be kept. Start it first: skald dev --headless"
    );
    let folder = Folder::open(root, game)?;
    project(&folder).signed(&voice::author(), |p| on_files(p, &folder, None, name, &args))
}
