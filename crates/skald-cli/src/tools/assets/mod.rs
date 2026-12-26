mod add;
mod book;
mod find;
mod sheet;
mod source;
mod surface;
mod table;
#[cfg(test)]
mod tests;

use crate::{client::pretty, tools::table as line};
use anyhow::Result;
use skald_core::files::Workspace;
use skald_edit::{
    Value,
    actions::{Action, Args, act},
    json,
};
use source::Desk;

pub use table::ALL;

pub struct Assets;
pub type Cmd = line::Cmd<Assets>;

impl line::Table for Assets {
    type On = Desk;
    fn all() -> &'static [Action<Desk>] {
        ALL
    }
}

pub fn run(root: &Workspace, game: &str, cmd: &Cmd) -> Result<()> {
    println!("{}", pretty(&call(root, game, cmd.name, &cmd.args)?));
    Ok(())
}
pub fn call(root: &Workspace, game: &str, name: &str, args: &Args) -> Result<Value> {
    on(&mut Desk::open(root, game)?, name, args)
}
fn on(desk: &mut Desk, name: &str, args: &Args) -> Result<Value> {
    let answer = act(ALL, desk, name, args)?;
    let mut value = json!(answer);
    if let Some(all) = value.as_object_mut().filter(|_| answer.changed.is_empty()) {
        all.remove("changed");
    }
    Ok(value)
}
