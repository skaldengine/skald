mod add;
mod card;
mod clean;
mod deal;
mod examples;
mod fetch;
mod find;
mod line;
mod list;
mod new;
mod own;
mod permit;
mod remove;
mod shop;
pub mod source;
mod stock;
mod table;
#[cfg(test)]
mod tests;
mod trial;
mod update;
mod uses;
mod what;

pub use card::{Card, text as cards};
pub use examples::{example, examples, online};
pub use line::Cmd;

use crate::{
    client::{pretty, say},
    place::Place,
};
use anyhow::{Result, bail, ensure};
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
    if let Some(answer) = permit::permit(here, &mut shop, cmd)? {
        say(&answer);
        return Ok(());
    }
    let mut value = on(&mut shop, cmd.name, &cmd.args)?;
    if value.get("ask").is_some() && is_asked() {
        if !says_yes(&format!("{}Install?", card::text(&Vec::<Card>::deserialize(&value["ask"])?)))? {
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
pub fn fetch_for(root: &Workspace, game: &str, yes: bool) -> Result<Vec<Card>> {
    fetch_all(&mut Shop::open(root, Ok(game.into()))?, yes)
}
fn fetch_all(shop: &mut Shop, yes: bool) -> Result<Vec<Card>> {
    shop.shown = yes;
    let value = on(shop, "package.fetch", &Args::from(json!({ "yes": yes })))?;
    Ok(value.get("ask").map(Vec::<Card>::deserialize).transpose()?.unwrap_or_default())
}
pub fn add_to(root: &Workspace, game: &str, names: &[String]) -> Result<()> {
    take_all(&mut Shop::open(root, Ok(game.into()))?, names)
}
fn take_all(shop: &mut Shop, names: &[String]) -> Result<()> {
    let value = on(shop, "package.add", &Args::from(json!({ "what": names })))?;
    let all = names.join(" ");
    ensure!(value.get("ask").is_none(), "nothing was changed, first look at what comes: skald package add {all}");
    Ok(())
}
pub fn is_asked() -> bool {
    stdin().is_terminal() && stderr().is_terminal()
}
pub fn says_yes(question: &str) -> Result<bool> {
    eprint!("{question} [y/N] ");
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
