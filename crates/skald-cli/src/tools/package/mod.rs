mod add;
mod card;
mod clean;
mod deal;
mod fetch;
mod find;
mod line;
mod list;
mod new;
mod own;
mod remove;
mod shop;
mod source;
mod stock;
mod table;
#[cfg(test)]
mod tests;
mod trial;
mod update;
mod uses;
mod what;

pub use line::Cmd;

use crate::{client::pretty, place::Place};
use anyhow::{Result, bail};
use card::Card;
use serde::Deserialize;
use shop::Shop;
use skald_core::files::Workspace;
use skald_edit::{
    Value,
    actions::{Args, Effect, act, find as command},
    json,
};
use std::io::{IsTerminal, Write, stderr, stdin};
use table::ALL;

pub fn run(here: &Place, cmd: &Cmd) -> Result<()> {
    let game = here.game().map(String::from).map_err(|e| format!("{e:#}"));
    let mut shop = Shop::open(&here.root, game)?;
    let mut value = on(&mut shop, cmd.name, &cmd.args)?;
    if value.get("ask").is_some() && stdin().is_terminal() && stderr().is_terminal() {
        if !agreed(&value["ask"])? {
            bail!("nothing was changed");
        }
        let mut args = cmd.args.clone();
        args.0.insert("yes".into(), json!(true));
        shop.shown = true;
        value = on(&mut shop, cmd.name, &args)?;
    }
    println!("{}", pretty(&value));
    Ok(())
}
pub fn fetch_for(root: &Workspace, game: &str) -> Result<()> {
    let mut shop = Shop::open(root, Ok(game.into()))?;
    on(&mut shop, "package.fetch", &Args::default()).map(drop)
}
fn agreed(ask: &Value) -> Result<bool> {
    eprint!("{}Install? [y/N] ", card::text(&Vec::<Card>::deserialize(ask)?));
    stderr().flush()?;
    let mut said = String::new();
    stdin().read_line(&mut said)?;
    Ok(["y", "yes"].contains(&said.trim().to_lowercase().as_str()))
}
fn on(shop: &mut Shop, name: &str, args: &Args) -> Result<Value> {
    let answer = act(ALL, shop, name, args)?;
    shop.save()?;
    let mut value = json!(answer);
    let nothing = answer.changed.is_empty();
    let changes = command(ALL, name)?.effect == Effect::Changes && !answer.more.contains_key("ask");
    if let Some(all) = value.as_object_mut().filter(|_| nothing && !changes) {
        all.remove("changed");
    }
    Ok(value)
}
